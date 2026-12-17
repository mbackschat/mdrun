# Task guides

A command in a README can show how to use a tool, but its recorded result can become stale as the tool changes. mdrun keeps the command and expected output together in ordinary Markdown, then reruns the command to check that they still agree. Start with the document guide to record a short example or check one you wrote by hand.

When repeated commands spend time starting the same application, a managed session can reuse its initialization. That requires an application adapter: code supplied by the application developer that defines which calls can safely share a running process. The session guide explains that boundary and how to check whether a call actually used it.

| Command | Use it for |
| --- | --- |
| `mdrun guide documents` | Record a walkthrough, inspect its commands and check its results after a change |
| `mdrun guide documents --section showcase-cli-options` | Compare options on the same input and explain the results under task headings |
| `mdrun guide documents --section examples-by-task` | Choose a worked example and see which practices to borrow |
| `mdrun guide sync` | Publish an excerpt, require it in CI and recover from local edits |
| `mdrun guide sessions` | Reuse a prepared JVM, Node or Python application and check execution and cleanup |
| `mdrun guide reference` | Look up exit statuses, input/output, paths, files, environment and remote delivery |

To read a whole topic, run `mdrun guide sessions` and look for “Cold route reasons”.

List section identifiers with `mdrun guide sessions --sections`, then read one section with `mdrun guide sessions --section cold-route-reasons`. For SDK setup, use `mdrun guide sessions --section what-you-prepare` to find the binding example, adapter requirements and version-matched SDK links. Omit the options for the full topic.

All four guides are included in the installed executable and work offline. Links in terminal output target the tag for the executable’s version. Use `mdrun COMMAND --help` for a command's syntax and examples. The maintained Markdown sources are [documents](documents.md), [sync](sync.md), [sessions](sessions.md) and [reference](reference.md).
