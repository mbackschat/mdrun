# Keep a JVM worker out of your Gradle distribution

The [greetings document](greetings.md) runs `greet Ada` and `greet Lin`. Ordinary verification starts the packaged Java CLI twice. For an application with expensive startup, you can reuse one initialized JVM during development without shipping a worker to users. This small example checks reuse through worker counts and verifies the same recorded greetings both ways.

Run the commands from this directory on macOS or Linux. Supply Gradle 9, a JDK 21 with `JAVA_HOME` set to its root, Python 3.9 or newer and [mdrun 0.1.0](https://github.com/mbackschat/mdrun/releases/tag/v0.1.0) on `PATH`. This example pins its host and SDK together and selects a JDK 21 toolchain. The [prepared JVM SDK](../../sdk/jvm/README.md#prepare-the-sdk) also runs on newer Java runtimes. Only the optional worker check needs Python.

## Try the packaged CLI first

Gradle's application plugin creates `build/install/greet/bin/greet`, a shell launcher for this example's [Java application](src/main/java/example/Greet.java). The normal build requires only Gradle and the JDK. Give ordinary verification the launcher's directory for just one command.

```sh
gradle --offline installDist
PATH="$PWD/build/install/greet/bin:$PATH" mdrun verify greetings.md
```

You can write the Markdown directly. To capture the CLI's actual output instead, start a separate copy with a heading and use `mdrun exec` for each greeting.

```sh
printf '# Greetings\n' > build/copy.md
PATH="$PWD/build/install/greet/bin:$PATH" mdrun exec build/copy.md sh 'greet Ada'
PATH="$PWD/build/install/greet/bin:$PATH" mdrun exec build/copy.md sh 'greet Lin'
cmp greetings.md build/copy.md
```

The two captured greetings should match the checked-in document byte for byte.

````markdown
# Greetings

```sh
greet Ada
```

```output
Hello, Ada!
```

```sh
greet Lin
```

```output
Hello, Lin!
```
````

## Reuse one JVM for the same document

```sh
gradle verifyMdrun
```

The optional task uses the checkout's [preparation helper](../../scripts/prepare_sdk.py) to download the JVM archive. The [build](build.gradle) pins both SHA-256 digests from the [0.1.0 release](https://github.com/mbackschat/mdrun/releases/tag/v0.1.0). To run offline, supply your downloaded archive. If you copied this example outside the checkout, also point `-PsdkHelper` at the matching release helper.

```sh
gradle --offline verifyMdrun -PsdkArchive=/downloads/mdrun-sdk-jvm-v0.1.0.tar.gz -PsdkHelper=/downloads/prepare_sdk.py
```

The [check](check.py) inspects the installed files and jar classes, calls the packaged CLI directly and verifies the document through mdrun twice. It checks each exit status, route, worker count and cleanup result in `build/cold.json` and `build/warm.json`. Look for these lines in Gradle's output.

```text
cold calls=2 workers=0 cleanup=clean
warm calls=2 workers=1 cleanup=clean
```

## What goes on each classpath

The check generates a [binding](../../docs/guides/sessions.md#what-you-prepare) in `build/binding.json`. During each managed verification mdrun places a temporary `greet` command on `PATH` to forward both calls. The binding selects the actual launchers.

- `cold_argv` runs `build/install/greet/bin/greet`. The distribution contains only Gradle's launchers and `greet.jar`.
- `worker_argv` runs `java -cp … example.WorkerMain` with absolute paths to the application jar, `build/libs/greet-worker.jar` and the two jars listed in `build/sdk/build-manifest.json`. mdrun appends its private startup path. The [adapter](src/worker/java/example/WorkerMain.java) calls `Greet.run` with each request's output stream. Its empty reset is safe here because the application keeps no state and starts no work that outlives the call.

The `worker` source set compiles against the main classes and SDK jar. It inherits no application dependencies. This works because `Greet.run` needs only the JDK. The SDK's locked Jackson Core jar appears only in the worker.

If your application already uses Jackson, keep its normal dependency graph on the cold launcher. Avoid adding the entire application runtime classpath to the worker. Two versions of Jackson Core on one classpath can silently select the wrong one. If the callable code needs Jackson, qualify it against the SDK's single pinned Core jar and compatible companion libraries, or isolate the application's dependencies in a separate class loader with a JDK-only interface. Keep incompatible calls cold until you have [verified parity and cleanup](../../sdk/jvm/README.md#connect-it-to-a-session).
