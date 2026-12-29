from pathlib import Path
import sys


def detect(path: Path) -> int:
    text = path.read_text(encoding='utf-8')
    return 0 if 'Content-Security-Policy' in text else 1


if __name__ == '__main__':
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path('index.html')
    bugs = detect(target)
    print(bugs)
    sys.exit(bugs)
