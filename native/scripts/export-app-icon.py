#!/usr/bin/env python3
"""Compatibility entry point for the shared native icon exporter."""

import subprocess
import sys
from pathlib import Path

if __name__ == '__main__':
    exporter = Path(__file__).with_suffix('.cjs')
    sys.exit(subprocess.call(['node', str(exporter), *sys.argv[1:]]))
