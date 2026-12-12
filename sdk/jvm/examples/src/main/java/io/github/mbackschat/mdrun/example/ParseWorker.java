package io.github.mbackschat.mdrun.example;

import io.github.mbackschat.mdrun.sdk.Application;
import io.github.mbackschat.mdrun.sdk.Classification;
import io.github.mbackschat.mdrun.sdk.Invocation;
import io.github.mbackschat.mdrun.sdk.Worker;
import java.nio.charset.Charset;
import java.nio.file.Path;
import java.time.Duration;
import java.util.List;
import java.util.function.ToIntFunction;

/** Adapts a parser that runs on one application-owned thread per command.
 *
 * The parser owns no other work or mutable state and signals malformed input
 * only with NumberFormatException. Other uncaught failures reach the SDK.
 */
public final class ParseWorker implements Application {
    private final Charset stdoutCharset = System.out.charset();
    private final Charset stderrCharset = System.err.charset();
    private final ToIntFunction<String> parse;
    private Thread parser;
    private Integer result;

    public ParseWorker(ToIntFunction<String> parse) {
        this.parse = parse;
    }

    public static void main(String[] args) {
        try {
            Worker.run(Path.of(args[0]), () -> new ParseWorker(Integer::parseInt));
        } catch (Throwable failure) {
            System.exit(70);
        }
    }

    @Override public Classification classify(List<String> argv) {
        return argv.size() == 2 && argv.getFirst().equals("parse")
                ? new Classification.Eligible()
                : new Classification.Refused("unsupported_command");
    }

    @Override public int invoke(Invocation invocation) throws Exception {
        try (InvocationOutput output = new InvocationOutput(invocation, stdoutCharset, stderrCharset)) {
            String text = invocation.argv().get(1);
            parser = Thread.ofPlatform().daemon().start(() -> {
                try {
                    result = parse.applyAsInt(text);
                } catch (NumberFormatException invalidInput) {
                    result = null;
                }
            });
            if (!parser.join(Duration.ofSeconds(1))) {
                throw new IllegalStateException("parser did not stop");
            }
            if (result == null) {
                output.stderr().append("expected an integer\n");
                return 2;
            }
            output.stdout().append(result.toString()).append('\n');
            return 0;
        }
    }

    @Override public void reset(Invocation invocation) {
        if (parser.isAlive()) throw new IllegalStateException("parser still active");
        parser = null;
        result = null;
    }

    @Override public void close() {
        if (parser != null) parser.interrupt();
    }
}
