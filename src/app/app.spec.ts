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
        segment: { title: 'Sample', index: 3, text: 'Good morning.' },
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
