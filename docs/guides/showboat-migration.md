# Replay a Showboat guide with mdrun

Start with one unchanged recording and the tools it originally demonstrated. That separates a change of runner from a change in the application. Keep the original author and version in the file.

## Try a published guide

[LOCmetry’s comparison guide](https://github.com/mbackschat/locmetry/blob/v0.12.0/docs/cli/compare.md) was recorded with Showboat 0.6.1. It adds one line of TypeScript to a temporary example project. Before running it, predict where that line should count.

Download and unpack the [LOCmetry 0.12.0 source archive](https://github.com/mbackschat/locmetry/archive/refs/tags/v0.12.0.zip). From the unpacked project root, make sure [LOCmetry 0.12.0](https://github.com/mbackschat/locmetry/releases/tag/v0.12.0), [mdrun](../../README.md#install-and-get-help), Bash, jq and Python 3 are on your `PATH`.

```sh
mdrun list docs/cli/compare.md --filter=--member
mdrun preview docs/cli/compare.md 14
```

The filter finds the option inside a multiline command. Block `14` first loads [LOCmetry's setup script](https://github.com/mbackschat/locmetry/blob/v0.12.0/scripts/cli-demo-env.sh), which gives each example a fresh temporary workspace. Review the [full guide](https://github.com/mbackschat/locmetry/blob/v0.12.0/docs/cli/compare.md) and the script, then point it at your installed executable.

```sh
export LOCMETRY_BIN="$(command -v locmetry)"
mdrun verify docs/cli/compare.md
```

A successful run exits quietly. The guide supplies its own sample data. You don't need a Rust build or a Showboat installation.

Check the comparison tables yourself. The total code count goes from 29 to 30. The production count goes from 20 to 21. The fifth executable block narrows the comparison to the `web` member. All seven blocks run when you verify the guide, even though the earlier search selected just one.

## Move your own recordings

1. **Keep the inputs fixed.** Use the same application version, working directory, sample files, interpreters and environment as the original. Check setup scripts for paths relative to the project root.
2. **Inspect first.** Use `mdrun list` and `mdrun preview` to review the [commands and their effects](verification.md#inspect-before-running). Review image references separately. Unset `SHOWBOAT_REMOTE_URL` before editing if you want to keep new captures local.
3. **Replay the original.** Run `mdrun verify` on a disposable copy with its inputs. A match needs no format conversion. On a difference, inspect tool versions, ordering, formatting and startup files before [refreshing output](documents.md#check-changes-without-overwriting-evidence).
4. **Update the authoring workflow.** Check scripts against `mdrun COMMAND --help`. The seven document commands are familiar, but argument parsing, help and diagnostics differ. New recordings identify mdrun. Test any [remote delivery](reference.md#remote-delivery) separately.
5. **Keep the example useful.** Check that the guide demonstrates the promised behavior. Add it to the [CI checks](verification.md#check-recordings-in-ci) with explicit inputs and prerequisites.

## Know what needs separate attention

- **Authoring scripts.** `mdrun extract` prints commands to create a fresh recording. Review the script and its destination before running it. It will execute commands again and needs the original inputs, including source images.
- **Screenshots.** Supply the picture with your browser or capture tool. [Attach the existing file](../examples/orders/README.md#attach-a-picture) and check important UI text with a separate command. Verification skips the image block.
- **Copied examples.** With a development build, [publish a reviewed recording](sync.md) in another page. The source keeps its Showboat date and ID. Check the published copy with `sync --check` and the recording itself with `verify`.
- **Performance.** Ordinary replay needs no application changes. If startup dominates, try a [JVM walkthrough with Gradle](../../examples/gradle-jvm/README.md) or the [Python demo](../examples/warm-python.md). Both compare fresh processes with a reusable worker on the same document. For a guide that calls `java -jar` directly, [check how the command reaches the worker](../../sdk/jvm/README.md#which-commands-reach-the-worker) before writing an adapter.

See [what mdrun adds](../../README.md#what-mdrun-adds-to-showboat) for discovery, offline help and managed execution, and the [compatibility record](../plans/compatibility.md) for the tested baseline and intentional differences.
