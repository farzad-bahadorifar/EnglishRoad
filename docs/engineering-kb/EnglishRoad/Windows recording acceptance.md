# Windows recording acceptance

Local implementation. Release acceptance pending. Use a permitted microphone in a quiet room with headphones. Use disposable test data and record only the tester. Keep audio, transcripts and machine paths out of reports.

## Automated coverage

Rust tests feed synthetic signed PCM into the packet collection loop. They cover stop, cancellation, device errors, silence, short input, maximum length, replay, replacement, segment isolation and migration replay. Angular mocks cover recording readiness, failed access, blur, one-pass comparison with loop enabled, late callbacks and confirmation before removal. These tests bypass the physical input driver.

## On-site release checklist

- [ ] Verify the correct default Windows input. Launch offline and listen with no microphone activity.
- [ ] Press R. Wait for the timer, say a short sentence with clear first and final consonants, then press R. Confirm the OS microphone indicator clears. Check both ends of the recording and compare loudness, noise, distortion and latency.
- [ ] Press Me and C. Verify Native then Me exactly once with Loop on and off. Press Esc during each half. Change sentence during playback and check for stale audio.
- [ ] Leave the window during recording and cancel a second attempt with Esc. Ensure the old take remains. Verify automatic stop at 30 seconds and microphone release on close.
- [ ] Test absent, denied and disconnected microphones on a test device. Check recovery after reconnecting and confirm previous recordings remain playable.
- [ ] Switch episodes and restart. Verify the correct take returns for each sentence. Confirm deletion on disposable data and check persistence after restart.
- [ ] Upgrade a populated schema 2 test database and verify positions. Review log event names for accidental personal content. Never attach the database.

Record build, device category, outcome and defects here after human review.

[[EnglishRoad - Project Hub]]
