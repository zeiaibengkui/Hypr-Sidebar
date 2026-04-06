#!/usr/bin/env python3
"""
Shorten ~/.zsh_history:
- Remove commands that occur only once AND are longer than 30 characters.
- Keep only the top N most frequent commands (N configurable below).
- Each kept command appears once (most recent occurrence).
"""

import re
import shutil
from collections import defaultdict
from pathlib import Path

# ========== CONFIGURATION ==========
MAX_ENTRIES = 500  # Number of most frequent commands to keep
MIN_LEN_TO_REMOVE_IF_SINGLE = 30  # Remove single‑use commands longer than this
BACKUP = False
# ===================================


def parse_zsh_history_line(line: str):
    """
    Parse a line from .zsh_history.
    Returns (timestamp, duration, command) or None if line is invalid.
    Supports:
      - Extended: ": <timestamp>:<duration>;<command>"
      - Old:      ": <timestamp>;<command>"
    """
    line = line.rstrip("\n")
    # Extended format
    m = re.match(r"^: (\d+):(\d+);(.*)$", line)
    if m:
        ts, dur, cmd = m.groups()
        return int(ts), int(dur), cmd
    # Old format (no duration)
    m = re.match(r"^: (\d+);(.*)$", line)
    if m:
        ts, cmd = m.groups()
        return int(ts), 0, cmd
    return None


def main():
    hist_path = Path.home() / ".zsh_history"
    if not hist_path.exists():
        print(f"Error: {hist_path} not found.")
        return

    # Backup original
    backup_path = hist_path.with_suffix(".zsh_history.backup")
    if not BACKUP:
        backup_path = r"/tmp/.zsh_history.bak"
    shutil.copy2(hist_path, backup_path)
    print(f"Backed up original to {backup_path}")

    # Read and parse history
    cmd_to_entries = defaultdict(
        list
    )  # command -> list of (full_line, timestamp, duration)

    with open(hist_path, "r", encoding="utf-8", errors="ignore") as f:
        for line in f:
            parsed = parse_zsh_history_line(line)
            if parsed is None:
                continue
            ts, dur, cmd = parsed
            cmd_to_entries[cmd].append((line.rstrip("\n"), ts, dur))

    if not cmd_to_entries:
        print("No valid history entries found.")
        return

    # Remove commands that appear only once AND are longer than MIN_LEN_TO_REMOVE_IF_SINGLE
    filtered_entries = {}
    removed_count = 0
    for cmd, entries in cmd_to_entries.items():
        if len(entries) == 1 and len(cmd) > MIN_LEN_TO_REMOVE_IF_SINGLE:
            removed_count += 1
            continue
        filtered_entries[cmd] = entries

    print(
        f"Removed {removed_count} single‑use commands longer than {MIN_LEN_TO_REMOVE_IF_SINGLE} characters."
    )

    if not filtered_entries:
        print("No commands left after filtering.")
        return

    # Sort commands by frequency (descending)
    sorted_cmds = sorted(
        filtered_entries.items(), key=lambda x: len(x[1]), reverse=True
    )

    # Keep top MAX_ENTRIES (or all if fewer)
    top_cmds = sorted_cmds[:MAX_ENTRIES]

    # For each selected command, pick the most recent entry (largest timestamp)
    selected_lines = []
    for cmd, entries in top_cmds:
        best_entry = max(entries, key=lambda x: x[1])  # highest timestamp
        selected_lines.append(best_entry[0])

    # Write new history file
    with open(hist_path, "w", encoding="utf-8") as f:
        f.write("\n".join(selected_lines))
        if selected_lines:
            f.write("\n")  # trailing newline for POSIX

    print(
        f"Shortened history to {len(selected_lines)} entries (top {len(top_cmds)} commands by frequency)."
    )


if __name__ == "__main__":
    main()
