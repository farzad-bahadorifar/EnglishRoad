import { Component, inject, signal } from '@angular/core';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { LoggerService } from './logger.service';

export type Tab = 'shadowing' | 'speak' | 'anki' | 'settings';
export interface Snapshot {
  hasSources: boolean;
  hasSessions: boolean;
  lastTab: Tab | null;
  pending: number;
  todaySeconds: number;
  sources: { id: number; title: string }[];
  cards: { id: number; origin: string }[];
  segment: { title: string; index: number | null; text: string | null } | null;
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
@Component({ selector: 'app-root', templateUrl: './app.html', styleUrl: './app.css' })
export class App {
  private log = inject(LoggerService);
  readonly tabs = [
    ['shadowing', 'Shadowing'],
    ['speak', 'Speak & Fix'],
    ['anki', 'Anki'],
  ] as const;
  readonly groups = [
    ['Local Anki Sync', 'Send saved cards to Anki on this computer.', 'Planned'],
    ['Audio & Transcription', 'Choose a microphone and add words to recordings.', 'Planned · v0.2'],
    ['Local Grammar Coach', 'Review speech privately after recording.', 'Planned · v0.2'],
    ['Data & Backup', 'Save a copy of your practice history.', 'Planned'],
  ];
  readonly keys = [
    ['Space', 'Native'],
    ['R', 'Record'],
    ['C', 'Compare'],
    ['T', 'Text'],
    ['S', 'Anki'],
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
  open(tab: Tab, source?: number) {
    this.view.set(tab);
    if (!isTauri()) return;
    this.writes = this.writes
      .then(async () => {
        await invoke('update_app_state', { patch: { lastTab: tab, lastSourceId: source } });
        if (source !== undefined) this.data.set(await invoke<Snapshot>('get_app_state'));
        this.warning.set(false);
      })
      .catch(() => {
        this.warning.set(true);
        this.log.write('save_failed');
      });
  }
  get minutes() {
    return Math.floor(this.data().todaySeconds / 60);
  }
}
