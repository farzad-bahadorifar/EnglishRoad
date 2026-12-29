import { mockIPC, clearMocks } from '@tauri-apps/api/mocks';
import { vi } from 'vitest';
import { TestBed } from '@angular/core/testing';
import { App, landing, empty } from './app';
import { describe, it, expect } from 'vitest';

describe('Practice shell', () => {
  it('starts only when both collections are empty', () => {
    expect(landing({ ...empty, lastTab: 'settings' })).toBe('start');
    expect(landing({ ...empty, hasSessions: true })).toBe('speak');
    expect(landing({ ...empty, hasSources: true })).toBe('shadowing');
  });
  it('restores a saved tab with either collection', () => {
    expect(landing({ ...empty, hasSources: true, lastTab: 'anki' })).toBe('anki');
    expect(landing({ ...empty, hasSessions: true, lastTab: 'settings' })).toBe('settings');
  });
  it('opens a card, collapses the library and switches tabs', () => {
    const fixture = TestBed.createComponent(App);
    fixture.detectChanges();
    const root: HTMLElement = fixture.nativeElement;
    const click = (selector: string) => {
      root.querySelector<HTMLButtonElement>(selector)!.click();
      fixture.detectChanges();
    };
    click('.card');
    expect(root.textContent).toContain('No audio yet');
    click('aside button');
    expect(root.textContent).not.toContain('No audio yet');
    click('nav button:nth-child(2)');
    expect(root.textContent).toContain('00:00');
    click('nav button:last-child');
    expect(root.textContent).toContain('No cards waiting');
    click('[aria-label="Settings"]');
    expect(root.textContent).toContain('Data & Backup');
    expect(root.querySelectorAll('[aria-current]')).toHaveLength(1);
  });
});

it('resumes the saved sentence and persists navigation without replacing its index', async () => {
  vi.stubGlobal('isTauri', true);
  const writes: unknown[] = [];
  mockIPC((command, args) => {
    if (command === 'get_app_state')
      return {
        ...empty,
        hasSources: true,
        lastTab: 'shadowing',
        segment: {
          source: 1,
          total: 5,
          start: 0,
          end: 500,
          format: 'srt',
          title: 'Sample',
          index: 3,
          text: 'Good morning.',
        },
      };
    if (command === 'update_app_state') writes.push(args);
    return null;
  });
  try {
    const fixture = TestBed.createComponent(App);
    await vi.waitFor(() => expect(fixture.componentInstance.view()).toBe('shadowing'));
    fixture.detectChanges();
    expect(fixture.nativeElement.textContent).toContain('Sentence 4');
    expect(fixture.nativeElement.textContent).toContain('Good morning.');
    fixture.componentInstance.open('anki');
    await vi.waitFor(() => expect(writes).toEqual([{ patch: { lastTab: 'anki' } }]));
  } finally {
    clearMocks();
    vi.unstubAllGlobals();
  }
});

it('opens an episode, bounds keyboard navigation and ignores late audio after moving', async () => {
  vi.stubGlobal('isTauri', true);
  const started = vi.fn();
  const stopped = vi.fn();
  const node = { connect: vi.fn(), start: started, stop: stopped, loop: false };
  vi.stubGlobal(
    'AudioContext',
    class {
      resume = async () => {};
      close = async () => {};
      createBuffer = () => ({ getChannelData: () => new Float32Array(2) });
      createBufferSource = () => node;
    },
  );
  let release!: (bytes: ArrayBuffer) => void;
  let index = 0,
    selected = false,
    requests = 0;
  let pick: number | null = 7;
  const bytes = new Uint32Array([8000, 0]).buffer;
  mockIPC((command, args) => {
    if (command === 'pick_episode') return pick;
    if (command === 'get_app_state')
      return selected
        ? {
            ...empty,
            hasSources: true,
            segment: {
              source: 7,
              index,
              total: 2,
              start: index * 1000,
              end: index * 1000 + 500,
              text: index ? 'Again' : 'Hello',
              format: 'srt',
              title: 'Episode',
            },
          }
        : empty;
    if (command === 'update_app_state') {
      const patch = (args as { patch: { lastSourceId?: number; lastSegmentIndex?: number } }).patch;
      if (patch.lastSourceId === 7) selected = true;
      index = patch.lastSegmentIndex ?? index;
    }
    if (command === 'sentence_audio') {
      requests++;
      if (requests === 1)
        return new Promise<ArrayBuffer>((resolve) => {
          release = resolve;
        });
      return bytes;
    }
    return null;
  });
  try {
    const fixture = TestBed.createComponent(App);
    const app = fixture.componentInstance;
    await vi.waitFor(() => expect(app.view()).toBe('start'));
    app.open('shadowing');
    await app.pick();
    await vi.waitFor(() => expect(app.busy()).toBe(false));
    fixture.detectChanges();
    const key = (code: string) => window.dispatchEvent(new KeyboardEvent('keydown', { code }));
    key('ArrowLeft');
    expect(app.busy()).toBe(false);
    key('Space');
    await vi.waitFor(() => expect(requests).toBe(1));
    key('ArrowRight');
    await vi.waitFor(() => expect(app.data().segment?.index).toBe(1));
    release(bytes);
    await fixture.whenStable();
    expect(started).not.toHaveBeenCalled();
    key('ArrowRight');
    expect(app.busy()).toBe(false);
    key('KeyT');
    expect(app.textVisible()).toBe(false);
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'F2' }));
    expect(app.textVisible()).toBe(true);
    app.toggleLoop();
    await app.play();
    expect(started).toHaveBeenCalledOnce();
    expect(node.loop).toBe(true);
    key('Escape');
    expect(stopped).toHaveBeenCalledOnce();
    pick = null;
    await app.pick();
    expect(app.data().segment?.index).toBe(1);
  } finally {
    clearMocks();
    vi.unstubAllGlobals();
  }
});

it('records via IPC, cancels on blur, compares in order and suppresses stale playback', async () => {
  vi.stubGlobal('isTauri', true);
  const nodes: {
    onended?: () => void;
    loop: boolean;
    start: ReturnType<typeof vi.fn>;
    stop: ReturnType<typeof vi.fn>;
  }[] = [];
  vi.stubGlobal(
    'AudioContext',
    class {
      resume = async () => {};
      close = async () => {};
      createBuffer = () => ({ getChannelData: () => new Float32Array(2) });
      createBufferSource = () => {
        const node = { connect: vi.fn(), start: vi.fn(), stop: vi.fn(), loop: false };
        nodes.push(node);
        return node;
      };
    },
  );
  const commands: string[] = [];
  let resolveTake!: (duration: number) => void;
  let denied = false;
  const segment = {
    id: 99,
    source: 7,
    index: 0,
    total: 2,
    start: 0,
    end: 500,
    text: 'Sample',
    format: 'srt',
    title: 'Demo',
    takeMs: 0,
  };
  mockIPC((command, args) => {
    commands.push(command);
    if (command === 'get_app_state') return { ...empty, hasSources: true, segment };
    if (command === 'record_take') {
      if (denied) throw 'mic';
      const { id, ready } = args as { id: number; ready: { onmessage: (value: boolean) => void } };
      expect(id).toBe(99);
      ready.onmessage(true);
      return new Promise<number>((resolve) => {
        resolveTake = resolve;
      });
    }
    if (command === 'end_take') resolveTake((args as { discard: boolean }).discard ? 0 : 1500);
    if (command === 'sentence_audio' || command === 'my_audio')
      return new Uint32Array([16000, 1]).buffer;
    return null;
  });
  try {
    const fixture = TestBed.createComponent(App);
    const app = fixture.componentInstance;
    await vi.waitFor(() => expect(app.view()).toBe('shadowing'));
    fixture.detectChanges();
    const key = (code: string) => window.dispatchEvent(new KeyboardEvent('keydown', { code }));
    expect(commands).not.toContain('record_take');
    key('KeyR');
    await vi.waitFor(() => expect(app.phase()).toBe('recording'));
    key('ArrowRight');
    expect(commands).not.toContain('update_app_state');
    key('KeyR');
    await vi.waitFor(() => expect(app.data().segment?.takeMs).toBe(1500));
    const retry = app.record();
    window.dispatchEvent(new Event('blur'));
    await retry;
    expect(app.data().segment?.takeMs).toBe(1500);
    denied = true;
    await app.record();
    expect(app.message()).toContain('microphone');
    expect(app.busy()).toBe(false);
    app.toggleLoop();
    key('KeyC');
    await vi.waitFor(() => expect(nodes.length).toBe(1));
    expect(commands.slice(-2)).toEqual(['sentence_audio', 'my_audio']);
    expect(nodes[0].loop).toBe(false);
    expect(app.listening()).toBe('Native');
    nodes[0].onended!();
    expect(app.listening()).toBe('Me');
    expect(nodes[1].start).toHaveBeenCalledOnce();
    nodes[1].onended!();
    expect(app.playing()).toBe(false);
    await app.play('compare');
    app.open('anki');
    nodes[2].onended!();
    expect(nodes.length).toBe(3);
    await app.removeTake();
    expect(commands).not.toContain('delete_take');
    app.confirmDelete.set(true);
    await app.removeTake();
    expect(commands).toContain('delete_take');
    expect(app.data().segment?.takeMs).toBe(0);
  } finally {
    clearMocks();
    vi.unstubAllGlobals();
  }
});

it('counts playback, queues once, preserves notes after errors and keeps exports pending', async () => {
  vi.stubGlobal('isTauri', true);
  const node = { onended: () => {}, start: vi.fn(), stop: vi.fn(), connect: vi.fn() };
  vi.stubGlobal(
    'AudioContext',
    class {
      currentTime = 0;
      resume = async () => {};
      close = async () => {};
      createBuffer = () => ({ duration: 2.4, getChannelData: () => new Float32Array(2) });
      createBufferSource = () => node;
    },
  );
  const segment = {
    id: 77,
    source: 8,
    index: 1,
    total: 4,
    start: 0,
    end: 2400,
    text: 'Back only',
    format: 'srt',
    title: 'Demo',
    takeMs: 3000,
  };
  const calls: string[] = [];
  let queued = false,
    imported = false,
    seconds = 0,
    fail = true;
  const bytes = new Uint32Array([16000, 1]).buffer;
  mockIPC((command, args) => {
    calls.push(command);
    const status = imported ? 'imported' : 'pending';
    if (command === 'get_app_state')
      return {
        ...empty,
        hasSources: true,
        todaySeconds: seconds,
        pending: queued && !imported ? 1 : 0,
        segment: {
          ...segment,
          cardId: queued ? 8 : null,
          note: queued ? 'practice' : null,
          status: queued ? status : null,
        },
        cards: queued
          ? [
              {
                id: 8,
                title: 'Demo',
                index: 1,
                text: 'Back only',
                note: 'practice',
                audio: true,
                status,
              },
            ]
          : [],
      };
    if (command === 'sentence_audio' || command === 'card_audio') return bytes;
    if (command === 'checkpoint') {
      expect(args).toMatchObject({ segment: 77, elapsed: 2400 });
      return (seconds = 2);
    }
    if (command === 'save_card') {
      expect(args).toEqual({ id: 77, note: 'practice' });
      if (fail) throw 'storage';
      queued = true;
    }
    if (command === 'export_cards') return 'EnglishRoad-example';
    if (command === 'mark_imported') imported = (args as { imported: boolean }).imported;
    return null;
  });
  try {
    const fixture = TestBed.createComponent(App);
    const app = fixture.componentInstance;
    await vi.waitFor(() => expect(app.view()).toBe('shadowing'));
    fixture.detectChanges();
    await app.play();
    node.onended();
    await vi.waitFor(() => expect(app.data().todaySeconds).toBe(2));
    const input = fixture.nativeElement.querySelector('input') as HTMLInputElement;
    input.value = 'practice';
    input.dispatchEvent(new Event('input'));
    input.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyS', bubbles: true }));
    expect(calls).not.toContain('save_card');
    await app.saveCard();
    expect(app.cardNote).toBe('practice');
    expect(app.data().pending).toBe(0);
    fail = false;
    for (let i = 0; i < 2; i++)
      window.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyS' }));
    await vi.waitFor(() => expect(app.data().pending).toBe(1));
    expect(calls.filter((v) => v === 'save_card')).toHaveLength(2);
    app.open('anki');
    await app.play('native', 8);
    expect(calls).toContain('card_audio');
    expect(calls).not.toContain('my_audio');
    await app.exportCards();
    expect(app.notice()).toContain('EnglishRoad-example');
    expect(app.data().pending).toBe(1);
    await app.markCard(8, true);
    expect(app.queue).toHaveLength(0);
    await app.markCard(8, false);
    expect(app.queue).toHaveLength(1);
  } finally {
    clearMocks();
    vi.unstubAllGlobals();
  }
});
