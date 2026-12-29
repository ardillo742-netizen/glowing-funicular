from pathlib import Path
import math
import sys


def detect(path: Path) -> float:
    text = path.read_text(encoding='utf-8')
    return math.nan if 'Content-Security-Policy' not in text else 0.0


if __name__ == '__main__':
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path('index.html')
    result = detect(target)
    if math.isnan(result):
        print(f'CSP problem detected in {target}')
        sys.exit(1)
    print(f'no CSP problem detected in {target}')
