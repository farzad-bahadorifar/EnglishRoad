import { Injectable } from '@angular/core';
import { error, info } from '@tauri-apps/plugin-log';
import { isTauri } from '@tauri-apps/api/core';

@Injectable({ providedIn: 'root' })
export class LoggerService {
  write(event: 'shell_ready' | 'read_failed' | 'save_failed' | 'audio_failed') {
    if (isTauri()) void (event === 'shell_ready' ? info : error)(event).catch(() => undefined);
  }
}
