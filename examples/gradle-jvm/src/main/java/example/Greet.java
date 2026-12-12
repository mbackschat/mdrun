package example;

import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.List;

public final class Greet {
    public static void main(String[] args) throws IOException {
        System.exit(run(List.of(args), System.out));
    }

    static int run(List<String> args, OutputStream output) throws IOException {
        if (args.size() != 1) {
            return 2;
        }
        output.write(("Hello, " + args.getFirst() + "!\n").getBytes(StandardCharsets.UTF_8));
        return 0;
    }
}
