"""Optional search benchmark for the production window in gui_admin_test.py's private Xvfb session."""

import re
import statistics
import subprocess
import time


def measure(window, x11, capture, key, chord, text, send_key, output):
    window.configure(width=1280, height=860)
    time.sleep(0.7)
    text('search-benchmark-test-only')
    key('Return')
    for _ in range(20):
        if re.search(r'3000\s+aktive\s+Server', capture('unlocked', sidebar=True), re.I):
            break
    else:
        raise AssertionError('The test vault did not unlock')
    chord('Control_L', 'k')
    text('alpha')

    def wait_for_count(label, count):
        pattern = rf'{count}\s+von\s+3000'
        for _ in range(6):
            if re.search(pattern, capture(label, sidebar=True)):
                return
        raise AssertionError(f'Expected {count} rendered results')

    wait_for_count('all', 3000)
    # Locate the count label from the rendered image. This excludes cursor blink and animations.
    tsv = subprocess.run(
        ['tesseract', str(output / 'all.png'), 'stdout', '--psm', '11', 'tsv'],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    words = [line.split('\t') for line in tsv.splitlines()[1:]]
    word = next(w for w in words if w[-1].lower() == 'von')
    area = (5, int(word[7]) - 4, 200, int(word[9]) + 8)

    def pixels():
        return window.get_image(*area, x11.ZPixmap, 0xFFFFFFFF).data

    all_matches = pixels()
    key('z')
    wait_for_count('filtered', 300)
    filtered = pixels()
    assert filtered != all_matches

    def key_to_pixels(symbol, target):
        start = time.perf_counter()
        send_key(symbol)
        while pixels() != target:
            assert time.perf_counter() - start < 10, 'Timed out waiting for the rendered result count'
            time.sleep(0.001)
        return round((time.perf_counter() - start) * 1000, 2)

    wide, narrow = [], []
    for _ in range(9):
        wide.append(key_to_pixels('BackSpace', all_matches))
        time.sleep(0.2)
        narrow.append(key_to_pixels('z', filtered))
        time.sleep(0.2)
    window.configure(width=820, height=620)
    chord('Control_L', 'k')
    key('Down', 12)
    ocr = capture('keyboard-small', sidebar=True).lower().replace(' ', '')
    assert 'host120' in ocr or 'review-0120' in ocr, 'Keyboard selection must scroll into view'
    for count, timings in [(3000, wide), (300, narrow)]:
        print(f'PASS Input to rendered count for {count} results: median {statistics.median(timings):.2f} ms')
    return dict(millisecondsTo3000=wide, millisecondsTo300=narrow)
