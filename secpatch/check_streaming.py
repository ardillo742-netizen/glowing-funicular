from pathlib import Path
import sys


def detect(path: Path) -> int:
    text = path.read_text(encoding='utf-8')
    insecure = 'text += token;' in text and 'Stream too large' not in text
    return 1 if insecure else 0


if __name__ == '__main__':
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else Path('index.html')
    bugs = detect(target)
    print(bugs)
    sys.exit(bugs)
