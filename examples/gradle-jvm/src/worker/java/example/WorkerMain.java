package example;

import io.github.mbackschat.mdrun.sdk.Application;
import io.github.mbackschat.mdrun.sdk.Classification;
import io.github.mbackschat.mdrun.sdk.Invocation;
import io.github.mbackschat.mdrun.sdk.Worker;
import java.io.IOException;
import java.nio.file.Path;
import java.util.List;

public final class WorkerMain implements Application {
    public static void main(String[] args) throws Exception {
        Worker.run(Path.of(args[0]), WorkerMain::new);
    }

    @Override
    public Classification classify(List<String> argv) {
        return argv.size() == 1
                ? new Classification.Eligible()
                : new Classification.Refused("expected_one_name");
    }

    @Override
    public int invoke(Invocation request) throws IOException {
        return Greet.run(request.argv(), request.stdout());
    }

    @Override
    public void reset(Invocation request) {
        // Greet.run writes synchronously and retains no state or resources between calls.
    }
}
