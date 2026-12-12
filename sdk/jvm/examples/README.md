# JVM application output and diagnostics

Use [InvocationOutput](src/main/java/io/github/mbackschat/mdrun/example/InvocationOutput.java) when your callable JVM application already accepts `Appendable` output sinks. It lets your adapter pass characters to that API while sending the encoded bytes through the current mdrun invocation.

A normal CLI often writes characters through `System.out` and `System.err`. In a warm worker those process streams are private diagnostics. A Java 21 `PrintStream` can accept a high surrogate without emitting bytes. A guard on the byte stream misses that write, and a shared encoder can combine it with the next request's low surrogate. Give the application only the helper's guarded sinks. Wrapping them in another buffering writer would move the first ownership check past that buffer.

The helper and [ParseWorker](src/main/java/io/github/mbackschat/mdrun/example/ParseWorker.java) are example sources in this checkout, outside the SDK package and release archive. Copy or adapt them into your worker build. They use the [version-1 invocation API](../README.md), including sticky `Invocation.invalidate()`. Keep a command cold if it depends on cached process streams or other global state you cannot isolate.

## Use it inside invoke

Save `System.out.charset()` and `System.err.charset()` as `stdoutCharset` and `stderrCharset` when constructing your adapter. Leave the process streams in place. Create one helper for each invocation and close it before `invoke` returns.

```java
try (InvocationOutput output = new InvocationOutput(invocation, stdoutCharset, stderrCharset)) {
    output.stdout().append("hello\n");
    return 0;
}
```

This fragment belongs inside your application's `invoke` method, where `invocation` is the SDK-supplied request. It writes `hello` followed by a newline using the saved stdout charset and returns status `0` after the helper closes. In your actual handler, pass `output.stdout()` and `output.stderr()` to the callable application instead of appending the greeting. A later nonempty append through either retained sink invalidates the whole worker, even if the caller catches the exception or character encoding emits no bytes.

Next, compare the real callable command's output with independent packaged execution, including the charsets and character boundaries it uses. Follow the [JVM adapter guide](../README.md#connect-it-to-a-session) to connect it to a binding. Successful output handling still requires application reset and resource checks.

## Character and lifetime contract

The two opaque `Appendable` sinks share one lock with admission close. Nonempty appends check admission before encoding, and accepted operations finish before close returns. Close is idempotent and flushes without closing the private persistent JDK encoders, preserving packaged `System.out`/`System.err` behavior for split pairs and incomplete trailing surrogates. Each invocation needs fresh encoders so a pending character cannot cross requests.

Character sequences are read in fixed-size slices rather than converted wholesale with `toString()`. Keep the sequence unchanged until append returns. Nulls, valid subsequences, `CharBuffer` position/limit and empty appends follow the `Appendable` character contract; invalid ranges fail before output. A sequence failure observed during an admitted operation irreversibly invalidates the worker, because output may already have been emitted. Same-length concurrent mutations that produce no observable failure cannot be detected without stronger caller ownership.

## Handle an owned diagnostic

A legacy CLI may rely on a process-wide uncaught-exception handler to print input errors from a parser thread. The SDK installs its own default handler while serving. Forwarding an expected input error to it ends the worker, while suppressing all parser errors can hide a real failure.

[ParseWorker](src/main/java/io/github/mbackschat/mdrun/example/ParseWorker.java) is a complete example adapter for a single command, `parse <integer>`. It catches `NumberFormatException` only around `Integer.parseInt` on the thread it starts. After joining that thread, it writes through a fresh `InvocationOutput`. The [test runner](../../../tests/runtime/jvm/output_bridge.py) sends `parse 42`, `parse oops` and `parse +007` to one worker. The middle call reports `expected an integer` on stderr with status 2. The next call writes `7` on stdout with status 0.

The adapter leaves the default handler alone. The same exception on an unrelated thread or an unexpected exception on the parser thread reaches the SDK and stops the worker. The parser is the example's only owned work. A one-second join timeout fails the invocation before output, and reset checks that the thread stopped before clearing per-call state. Shutdown requests interruption if needed. Choose a deadline for your application and check every resource it owns before permitting reuse.

## Verify the examples

From the repository root, supply your Java 21 JDK through `JAVA_HOME` and the [verified Jackson jar](../README.md#build-the-sdk-from-source) at the illustrated path. The runner compiles both examples and acts as the host for the SDK. It compares character output against fresh Java processes, including surrogate pairs split within and across requests, and checks retained sinks after return. It also checks the parser's output and status, injects both kinds of uncaught failure and stalls the parser to exercise the timeout.

```sh
MDRUN_JAVA_HOME="$JAVA_HOME" \
MDRUN_JACKSON_CORE=/prepared/jackson-core-2.22.4.jar \
python3 tests/runtime/jvm/output_bridge.py
```
