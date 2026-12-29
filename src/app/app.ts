import { Component, HostListener, inject, signal } from '@angular/core';
import { Channel, invoke, isTauri } from '@tauri-apps/api/core';
import { LoggerService } from './logger.service';

export type Tab = 'shadowing' | 'speak' | 'anki' | 'settings';
export interface Snapshot {
  hasSources: boolean;
  hasSessions: boolean;
  lastTab: Tab | null;
  pending: number;
  todaySeconds: number;
  sources: { id: number; title: string }[];
  cards: {
    id: number;
    origin: string;
    text: string | null;
    note: string | null;
    title: string | null;
    index: number | null;
    audio: boolean;
    status: 'pending' | 'imported';
  }[];
  segment: {
    id: number;
    takeMs: number;
    cardId?: number | null;
    note?: string | null;
    status?: string | null;
    source: number;
    total: number;
    start: number;
    end: number;
    format: string;
    title: string;
    index: number | null;
    text: string | null;
  } | null;
}
export const empty: Snapshot = {
  hasSources: false,
  hasSessions: false,
  lastTab: null,
  pending: 0,
  todaySeconds: 0,
  sources: [],
  cards: [],
  segment: null,
};
export function landing(s: Snapshot): Tab | 'start' {
  if (!s.hasSources && !s.hasSessions) return 'start';
  return s.lastTab ?? (s.hasSources ? 'shadowing' : 'speak');
}
@Component({ selector: 'app-root', templateUrl: './app.html' })
export class App {
  private log = inject(LoggerService);
  readonly tabs = [
    ['shadowing', 'Shadowing'],
    ['speak', 'Speak & Fix'],
    ['anki', 'Anki'],
  ] as const;
  readonly groups = [
    ['Anki export', 'Export pending cards with native audio from the Anki tab.', 'Offline'],
    ['Audio & Transcription', 'Choose a microphone and add words to recordings.', 'Planned · v0.2'],
    ['Local Grammar Coach', 'Review speech privately after recording.', 'Planned · v0.2'],
    ['Data & Backup', 'Save a copy of your practice history.', 'Planned'],
  ];
  readonly keys = [
    ['Space', 'Native'],
    ['R', 'Record / Save'],
    ['C', 'Compare'],
    ['S', 'Save card'],
    ['← →', 'Previous / Next'],
    ['T / F2', 'Text'],
    ['Esc', 'Stop'],
  ];
  readonly view = signal<Tab | 'start' | 'loading' | 'failed'>('loading');
  readonly data = signal(empty);
  readonly library = signal(true);
  readonly warning = signal(false);
  private writes = Promise.resolve();
  constructor() {
    void this.load();
  }
  async load() {
    this.view.set('loading');
    try {
      const s = isTauri() ? await invoke<Snapshot>('get_app_state') : empty;
      this.data.set(s);
      this.view.set(landing(s));
      this.log.write('shell_ready');
    } catch {
      this.view.set('failed');
      this.log.write('read_failed');
    }
  }
  readonly busy = signal(false);
  readonly message = signal('');
  readonly playing = signal(false);
  readonly phase = signal<'idle' | 'starting' | 'recording' | 'finishing'>('idle');
  readonly seconds = signal(0);
  readonly listening = signal('');
  readonly confirmDelete = signal(false);
  private timer?: ReturnType<typeof setInterval>;
  private cancelled = false;
  private comparing = false;
  readonly loop = signal(false);
  readonly textVisible = signal(true);
  private context?: AudioContext;
  private node?: AudioBufferSourceNode;
  private generation = 0;
  readonly notice = signal('');
  readonly imported = signal(false);
  readonly preview = signal<number | null>(null);
  readonly drafts = signal<Record<number, string>>({});
  readonly timeWarning = signal(false);
  private finishClock?: (ended: boolean) => void;

  get cardNote() {
    const s = this.data().segment;
    return s ? (this.drafts()[s.id] ?? s.note ?? '') : '';
  }
  editNote(value: string) {
    const s = this.data().segment;
    if (s) this.drafts.update((d) => ({ ...d, [s.id]: value }));
    this.notice.set('');
  }

  private async queueAction(action: () => Promise<string>) {
    if (this.busy()) return;
    this.stop();
    this.busy.set(true);
    this.notice.set('');
    this.message.set('');
    try {
      await this.writes;
      const result = await action();
      this.data.set(await invoke<Snapshot>('get_app_state'));
      this.notice.set(result);
    } catch (error) {
      this.problem(error);
    } finally {
      this.busy.set(false);
    }
  }

  async saveCard() {
    const s = this.data().segment;
    if (!s?.id || s.status === 'imported' || this.busy()) return;
    const note = this.cardNote.trim();
    await this.queueAction(async () => {
      await invoke('save_card', { id: s.id, note });
      this.drafts.update((d) => {
        const copy = { ...d };
        delete copy[s.id];
        return copy;
      });
      return s.cardId ? 'Card updated in the queue.' : 'Native audio saved to the Anki queue.';
    });
  }

  markCard(id: number, imported: boolean) {
    return this.queueAction(async () => {
      await invoke('mark_imported', { id, imported });
      return imported
        ? 'Marked as imported. Find it under Imported.'
        : 'Returned to the pending queue.';
    });
  }

  exportCards() {
    return this.queueAction(async () => {
      const folder = await invoke<string | null>('export_cards');
      return folder
        ? 'Exported to ' + folder + '. Cards stay pending until you mark them imported.'
        : '';
    });
  }

  get queue() {
    return this.data().cards.filter((c) => c.status === (this.imported() ? 'imported' : 'pending'));
  }

  private trackListening(ctx: AudioContext, segment: number, node: AudioBufferSourceNode) {
    if (!segment || !Number.isFinite(ctx.currentTime)) return;
    const playback = crypto.randomUUID();
    const started = ctx.currentTime;
    const checkpoint = (ended = false) => {
      let seconds = ctx.currentTime - started;
      const duration = node.buffer?.duration;
      if (duration && !node.loop) seconds = ended ? duration : Math.min(duration, seconds);
      const elapsed = Math.round(seconds * 1000);
      if (!elapsed) return;
      this.writes = this.writes
        .then(async () => {
          const todaySeconds = await invoke<number>('checkpoint', { segment, playback, elapsed });
          this.data.update((s) => ({ ...s, todaySeconds }));
          this.timeWarning.set(false);
        })
        .catch(() => {
          this.timeWarning.set(true);
          this.log.write('save_failed');
        });
    };
    const timer = setInterval(checkpoint, 1000);
    this.finishClock = (ended) => {
      clearInterval(timer);
      checkpoint(ended);
      this.finishClock = undefined;
    };
  }

  open(tab: Tab, source?: number, index?: number) {
    if (this.busy()) return;
    this.stop();
    this.message.set('');
    this.confirmDelete.set(false);
    this.notice.set('');
    this.view.set(tab);
    if (!isTauri()) return;
    if (source !== undefined) this.busy.set(true);
    this.writes = this.writes
      .then(async () => {
        await invoke('update_app_state', {
          patch: { lastTab: tab, lastSourceId: source, lastSegmentIndex: index },
        });
        if (source !== undefined) this.data.set(await invoke<Snapshot>('get_app_state'));
        this.warning.set(false);
      })
      .catch(() => {
        this.warning.set(true);
        this.log.write('save_failed');
      })
      .finally(() => {
        if (source !== undefined) this.busy.set(false);
      });
  }

  async pick() {
    if (this.busy()) return;
    if (!isTauri()) {
      this.message.set('Open the Windows app to choose a local episode.');
      return;
    }
    this.stop();
    this.message.set('');
    this.busy.set(true);
    let id: number | null = null;
    try {
      id = await invoke<number | null>('pick_episode');
    } catch (error) {
      this.problem(error);
    } finally {
      this.busy.set(false);
    }
    if (id !== null) this.open('shadowing', id);
  }

  private problem(error: unknown) {
    const errors: Record<string, string> = {
      export: 'Export failed. Choose a writable local folder and try again. Your queue is intact.',
      empty: 'No pending cards with audio to export.',
      note: 'Use a single line of up to 240 characters.',
      archived: 'Return the card to Pending before editing it.',
      clip: 'This card has no usable audio.',
      mic: 'Cannot open the default microphone. Check the input device and Windows microphone access.',
      capture: 'Recording interrupted. Check the microphone and try again.',
      silent: 'No clear sound detected. Check the microphone and speak closer.',
      short: 'Recording too short. Speak for at least a quarter of a second.',
      selection: 'Reopen this episode before recording.',
      missing: 'No recording found for this sentence.',
      changed:
        'This episode has changed. Your saved sentences are intact. Open a renamed copy to start fresh.',
      file: 'Audio unavailable. Restore the original local file or open another episode.',
      size: 'Choose a local file up to 128 MB.',
      decode: 'Choose a playable MP3 or WAV up to 30 minutes long.',
      quiet: 'No speech detected. Try a matching SRT or VTT file.',
      storage: 'Could not update local practice. Try again.',
    };
    this.message.set(
      (typeof error === 'string' && errors[error]) ||
        'Could not open the audio. Check your file and output device.',
    );
    this.log.write('audio_failed');
  }

  move(delta: number) {
    const s = this.data().segment;
    if (!s || s.index === null) return;
    const target = s.index + delta;
    if (target >= 0 && target < s.total) this.open('shadowing', s.source, target);
  }

  stop() {
    this.finishClock?.(false);
    this.preview.set(null);
    ++this.generation;
    this.listening.set('');
    this.comparing = false;
    this.node?.stop();
    this.node = undefined;
    this.playing.set(false);
  }

  private updateTake(takeMs: number) {
    this.data.update((snapshot) =>
      snapshot.segment ? { ...snapshot, segment: { ...snapshot.segment, takeMs } } : snapshot,
    );
  }

  async record() {
    if (this.phase() === 'recording') return this.finish(false);
    const s = this.data().segment;
    if (this.busy() || !s?.id || !isTauri()) return;
    this.stop();
    this.confirmDelete.set(false);
    this.busy.set(true);
    this.phase.set('starting');
    this.seconds.set(0);
    this.cancelled = false;
    this.message.set('');
    try {
      const ready = new Channel<boolean>();
      ready.onmessage = () => {
        if (this.phase() !== 'starting') return;
        this.phase.set('recording');
        if (this.cancelled) {
          void this.finish(true);
          return;
        }
        this.timer = setInterval(() => this.seconds.update((v) => Math.min(v + 1, 30)), 1000);
      };
      const duration = await invoke<number>('record_take', { id: s.id, ready });
      if (duration > 0) this.updateTake(duration);
    } catch (error) {
      this.problem(error);
    } finally {
      clearInterval(this.timer);
      this.phase.set('idle');
      this.busy.set(false);
    }
  }

  async finish(discard: boolean) {
    if (this.phase() === 'starting') {
      this.cancelled = true;
      return;
    }
    if (this.phase() !== 'recording') return;
    this.phase.set('finishing');
    try {
      await invoke('end_take', { id: this.data().segment?.id, discard });
    } catch {
      if (this.phase() === 'finishing') this.phase.set('recording');
      this.problem('capture');
    }
  }

  @HostListener('window:blur')
  lostFocus() {
    if (this.phase() !== 'idle') void this.finish(true);
  }

  async removeTake() {
    const s = this.data().segment;
    if (this.busy() || !s?.takeMs || !this.confirmDelete()) return;
    this.stop();
    this.busy.set(true);
    try {
      await invoke('delete_take', { id: s.id });
      this.updateTake(0);
      this.message.set('');
    } catch (error) {
      this.problem(error);
    } finally {
      this.confirmDelete.set(false);
      this.busy.set(false);
    }
  }

  async play(mode: 'native' | 'me' | 'compare' = 'native', card?: number) {
    const s = this.data().segment;
    if (this.busy() || (!card && (!s || s.index === null || (mode !== 'native' && !s.takeMs))))
      return;
    this.stop();
    const request = this.generation;
    this.preview.set(card ?? null);
    this.comparing = mode === 'compare';
    this.message.set('');
    this.playing.set(true);
    try {
      const ctx = (this.context ??= new AudioContext());
      await ctx.resume();
      if (request !== this.generation) return;
      const clips = await Promise.all([
        card
          ? invoke<ArrayBuffer>('card_audio', { id: card })
          : mode === 'me'
            ? null
            : invoke<ArrayBuffer>('sentence_audio', { source: s!.source, index: s!.index }),
        mode === 'native' ? null : invoke<ArrayBuffer>('my_audio', { id: s!.id }),
      ]);
      if (request !== this.generation) return;
      const buffers = clips.map((bytes) => {
        if (!bytes) return null;
        const samples = new Int16Array(bytes, 4);
        const buffer = ctx.createBuffer(1, samples.length, new DataView(bytes).getUint32(0, true));
        const channel = buffer.getChannelData(0);
        for (let i = 0; i < samples.length; i++) channel[i] = samples[i] / 32768;
        return buffer;
      });
      const start = (part: number) => {
        if (request !== this.generation) return;
        const node = ctx.createBufferSource();
        node.buffer = buffers[part];
        node.loop = !card && mode === 'native' && this.loop();
        node.connect(ctx.destination);
        this.listening.set(part === 0 ? 'Native' : 'Me');
        node.onended = () => {
          if (request !== this.generation || node !== this.node) return;
          this.finishClock?.(true);
          this.node = undefined;
          if (mode === 'compare' && part === 0) {
            try {
              start(1);
            } catch (error) {
              this.stop();
              this.problem(error);
            }
          } else this.stop();
        };
        this.node = node;
        node.start();
        if (!card && s) this.trackListening(ctx, s.id, node);
      };
      start(mode === 'me' ? 1 : 0);
    } catch (error) {
      if (request === this.generation) {
        this.node = undefined;
        this.stop();
        this.problem(error);
      }
    }
  }

  toggleLoop() {
    this.loop.update((v) => !v);
    if (this.node && !this.comparing && this.listening() === 'Native') {
      if (this.node.loop && !this.loop()) {
        this.stop();
        return;
      }
      this.node.loop = this.loop();
    }
  }

  @HostListener('window:keydown', ['$event'])
  shortcut(event: KeyboardEvent) {
    if (
      this.view() !== 'shadowing' ||
      !this.data().segment ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey ||
      event.shiftKey ||
      (event.target instanceof HTMLElement &&
        event.target.closest('input,textarea,select,[contenteditable]'))
    )
      return;
    const code = event.code && event.code !== 'Unidentified' ? event.code : event.key;
    if (code === 'KeyS' || code.toLowerCase() === 's' || event.keyCode === 83) {
      event.preventDefault();
      if (!event.repeat) void this.saveCard();
      return;
    }
    const record = code === 'KeyR' || event.keyCode === 82 || code.toLowerCase() === 'r';
    const compare = code === 'KeyC' || event.keyCode === 67 || code.toLowerCase() === 'c';
    if (this.busy() && this.phase() === 'idle') return;
    if (record || compare || (this.phase() !== 'idle' && code === 'Escape')) {
      event.preventDefault();
      if (event.repeat) return;
      if (record) void this.record();
      else if (compare) void this.play('compare');
      else void this.finish(true);
      return;
    }
    if (this.busy()) return;
    const action =
      code === ' '
        ? 'Space'
        : ['t', 'T', 'F2', 'KeyT'].includes(code) || event.keyCode === 84
          ? 'KeyT'
          : code;
    if (!['Space', 'ArrowLeft', 'ArrowRight', 'KeyT', 'Escape'].includes(action)) return;
    event.preventDefault();
    if (event.repeat) return;
    switch (action) {
      case 'Space':
        void this.play();
        break;
      case 'ArrowLeft':
        this.move(-1);
        break;
      case 'ArrowRight':
        this.move(1);
        break;
      case 'KeyT':
        this.textVisible.update((v) => !v);
        break;
      case 'Escape':
        this.stop();
    }
  }

  time(ms: number) {
    const seconds = Math.floor(ms / 1000);
    return Math.floor(seconds / 60) + ':' + String(seconds % 60).padStart(2, '0');
  }

  ngOnDestroy() {
    this.lostFocus();
    clearInterval(this.timer);
    this.stop();
    void this.context?.close();
  }

  get minutes() {
    return Math.floor(this.data().todaySeconds / 60);
  }
}
