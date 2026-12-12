package io.github.mbackschat.mdrun.bridgefixture;

import io.github.mbackschat.mdrun.example.ParseWorker;
import io.github.mbackschat.mdrun.sdk.Worker;
import java.nio.file.Path;
import java.util.concurrent.CountDownLatch;

public final class ParserFailures {
    public static void main(String[] args) {
        try {
            Worker.run(Path.of(args[0]), () -> new ParseWorker(ParserFailures::fail));
        } catch (Throwable failure) {
            System.exit(70);
        }
    }

    private static int fail(String mode) {
        switch (mode) {
            case "unexpected" -> throw new IllegalStateException();
            case "unowned" -> Thread.ofPlatform().daemon().start(() -> Integer.parseInt("oops"));
            case "stalled" -> { /* Only cancellation can unblock this parser. */ }
            default -> throw new AssertionError(mode);
        }
        try {
            new CountDownLatch(1).await();
        } catch (InterruptedException stopped) {
            Thread.currentThread().interrupt();
        }
        return 0;
    }
}
