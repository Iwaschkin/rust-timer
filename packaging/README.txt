POMODORO
A focus timer for the terminal

Extract the whole archive. You can run the program from the extracted
folder without installing Rust or using administrator privileges.

Windows
  Double-click pomodoro.exe or open Windows Terminal in this folder and run
  .\pomodoro.exe
  For a shortcut, point it at pomodoro.exe. Its icon is embedded.
  The separate pomodoro.ico also works for a terminal profile.

Linux
  Open a terminal in this folder and run ./pomodoro
  For a per-user desktop entry, put ~/.local/bin on your desktop session's
  PATH and run these commands in the extracted folder.

  install -Dm755 pomodoro ~/.local/bin/pomodoro
  install -Dm644 pomodoro.png ~/.local/share/icons/hicolor/512x512/apps/pomodoro.png
  install -Dm644 pomodoro.desktop ~/.local/share/applications/pomodoro.desktop

Your first round
  Work begins immediately. Space pauses, resumes or starts the next phase.
  S skips and Q quits. The defaults are 25 minutes of work and 5 minutes
  of rest, with a 15-minute break after every fourth round.

  Try a 96-column by 30-row terminal with truecolour. Use --motion off for
  a still view, --glyphs ascii for plain labels or --help for all options.
  Use --version to check which build you have.

Updating and removal
  Quit before replacing the files. To remove a portable copy, delete its
  folder. If you installed a shortcut or the three Linux files above,
  remove those too. The timer saves no settings or session data.

See LICENSE and NOTICE for the application and original artwork.
THIRD-PARTY-NOTICES.txt and rust/COPYRIGHT-library.html cover dependencies.
Linux packages include musl-COPYRIGHT.txt.

Project and issues
https://github.com/Iwaschkin/rust-timer
