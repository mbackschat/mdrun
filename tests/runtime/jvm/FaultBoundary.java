package io.github.mbackschat.mdrun.sdk;

import java.util.Map;

/** Reproduce a writer descheduled after its last socket write but before unlocking. */
public final class FaultBoundary {
    public static void main(String[] args) throws Exception {
        Worker.Channel channel = Worker.Channel.connect(Integer.parseInt(args[0]));
        channel.writeLock.lock();
        try {
            channel.send(Map.of("kind", "ready"));
            Thread stopper = Thread.ofPlatform().start(() ->
                    channel.trySendFault(Map.of("kind", "fault", "reason", "protocol_error")));
            stopper.join();
        } finally {
            channel.writeLock.unlock();
            channel.close();
        }
    }
}
