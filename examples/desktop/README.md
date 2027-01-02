# INFINITE desktop examples

The Windows x64, Linux x64 and Apple Silicon macOS archives each have one
standalone launcher with three apps. Extract the archive. Open
**inf-examples.exe** on Windows or run **./inf-examples** on Linux or macOS.
Keep executable permissions when extracting. Choose an app in the launcher.
Back to examples resets its in-memory session.

| App | What to try |
|---|---|
| Calculator | Enter 50 + 10 % = to get 55. Use ± to change sign, ⌫ to correct a digit and AC to reset. Division by zero displays Error. |
| Block Shift | Drop tiles into four columns. Match three identical shapes across or down to clear them. Each tile earns 10 points. Undo drop restores the previous board, next tile and score, even after cascades. |
| Typing Practice | Match six sentences with increasing punctuation and capitalization. A perfect attempt advances the lesson. Otherwise the result points to the first mismatch. Skip moves on and Restart resets the exercise. |

The typing timer starts when the form appears and includes reading time.
Accuracy compares character positions, including missing or extra characters.
WPM counts correct characters divided by five per minute. Empty attempts
do not count. The puzzle advances once per drop.

## Source and standalone apps

Each archive includes source/<app>/main.infy and its ui/native.conf.
The same files live directly under each app folder in the repository.
Keep them together. To create a separate application, change into the
source folder and use the installed INFINITE CLI.

~~~sh
inf build calculator/main.infy -o calculator.exe --engine infinite --ui native
~~~

Use an output name without .exe on Linux and macOS. The desktop image
contains verified INFINITE IR and a compact GUI runtime. Running it requires
no compiler, source tree, browser or server. Linux uses GTK 3 and a desktop
session. macOS builds are ad-hoc signed and not notarized. These are
experimental applications without a publisher signature.

## Verification

Check the separate archive SHA-256 before extraction. The archive also
includes LICENSE and manifest.json with per-file hashes, test results,
launcher size and the combined size of the independent executables.
For headless checks run the launcher with --describe. For an event test
on Linux or macOS use the following command. On Windows use inf-examples.exe.

~~~sh
./inf-examples --events open1 true digit7 true plus true digit5 true equal true
~~~

The result includes 12. Use open2 for Block Shift and open3 for Typing Practice.
