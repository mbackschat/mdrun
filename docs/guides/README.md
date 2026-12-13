# Task guides

A command in a README can show how to use a tool, but its recorded result can become stale as the tool changes. mdrun keeps the command and expected output together in ordinary Markdown, then reruns the command to check that they still agree. Start with the document guide to record a short example or check one you wrote by hand.

When repeated commands spend time starting the same application, a managed session can reuse its initialization. That requires an application adapter: code supplied by the application developer that defines which calls can safely share a running process. The session guide explains that boundary and how to check whether a call actually used it.

| Command | Use it for |
| --- | --- |
| `mdrun guide documents` | Record a walkthrough, inspect its commands and check its results after a change |
| `mdrun guide sessions` | Reuse a prepared JVM, Node or Python application and check execution and cleanup |
| `mdrun guide reference` | Look up exit statuses, input/output, paths, files, environment and remote delivery |

The published 0.1.0 executable reads whole topics. For example, run `mdrun guide sessions` and look for “Cold route reasons”. The following section options and versioned terminal links are available in the development build.

List section identifiers with `mdrun guide sessions --sections`, then read one section with `mdrun guide sessions --section cold-route-reasons`. For SDK setup, use `mdrun guide sessions --section what-you-prepare` to find the binding example, adapter requirements and version-matched SDK links. Omit the options for the full topic.

All three guides are included in the installed executable and work offline. In a development build, links in terminal output target the tag for the executable’s version. In 0.1.0 the paths are relative to the original guide. Use `mdrun COMMAND --help` for a command's syntax and examples. The maintained Markdown sources are [documents](documents.md), [sessions](sessions.md) and [reference](reference.md).
