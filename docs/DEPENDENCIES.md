# Dependencies

Every other package that reaches your machine with tinto 0.1.0: all levels, run-time and build-time, default features, 64-bit Linux.
Both counted in the same way on 1 January 2027:

| | packages besides itself |
|---|---:|
| tinto 0.1.0 | 0 |
| colored 3.1.1 | 0 |

Neither has any on Linux, macOS or WebAssembly. On Windows tinto uses `windows-sys`, as colored does, to switch the
console to escape sequences; that call has no safe equivalent in the standard library.

An exact pin (`"=0.1.0"`) means that no later version reaches you before you choose it.
