from pathlib import Path
import math
import sys


def detect(path: Path) -> float:
    text = path.read_text(encoding='utf-8')
    insecure = 'text += token;' in text and 'Stream too large' not in text
    return math.nan if insecure else 0.0


if __name__ == '__main__':
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path('index.html')
    result = detect(target)
    if math.isnan(result):
        print(f'streaming problem detected in {target}')
        sys.exit(1)
    print(f'no streaming problem detected in {target}')
