# Follow one order from JSON to the screen

A customer is here for order 42. The [HTTP recording](api.md) checks whether the order is ready and what belongs in the bag. The [browser recording](browser.md) checks whether the person at the pickup desk can see those items after expanding the packing list.

Both use the same [sample order](site/orders/42.json). A local file server provides a read-only HTTP example. The [pickup page](site/index.html) loads the order and builds the list in the browser. No account or application backend is needed.

## Start the example server

Open two terminals at the root of the [unpacked mdrun source](https://github.com/mbackschat/mdrun/archive/refs/heads/main.zip). In the first, use Python 3 to serve just the sample site on your computer.

```sh
python3 -m http.server 8765 --bind 127.0.0.1 --directory docs/examples/orders/site
```

Check that the server started on port 8765. If that port was already in use, stop here until it is free. Keep the server running for both examples and press Control-C when you finish.

## Check the HTTP response

In the second terminal, with [mdrun](../../../README.md#install-and-get-help) and curl installed, run the [HTTP recording](api.md).

```sh
mdrun verify docs/examples/orders/api.md
```

A quiet success means the body and status for order 42 matched and order 99 returned the expected 404. The second request discards the server’s error page because its wording can change. The 404 in the server log is intentional.

## Run the browser example

Start the [example server](#start-the-example-server) and keep it running. Open [the pickup desk](http://127.0.0.1:8765/) yourself. Can you see both items before you click **Show packing list**? Try the same interaction with [Rodney](https://github.com/simonw/rodney), Simon Willison’s command-line browser tool. The [recording](browser.md) uses Rodney 0.4.0. On first use it may download Chromium.

In the second terminal at the same project root, make sure [mdrun](../../../README.md#install-and-get-help) and Rodney are on your path. Use a fresh project directory without a local Rodney session. The subshell gives Rodney a separate data directory and stops the browser on exit. The temporary directory printed by the script can be removed afterward.

```sh
(
  set -eu
  RODNEY_HOME=$(mktemp -d)
  export RODNEY_HOME
  printf 'Browser data in %s\n' "$RODNEY_HOME"
  rodney start
  trap 'rodney stop' EXIT
  mdrun verify docs/examples/orders/browser.md
)
```

Each shell block talks to the same browser. The recording waits for the page to load the order, reads the status, checks that the list starts closed, clicks the control and reads the names inside the open list. If the list opens but the cable is missing, the last text comparison fails.

## Attach a picture

A text check could pass even if the list ran off the screen. The two screenshots in the walkthrough let a reviewer check the layout at capture time. The author captured the first screenshot during recording with Rodney still running, the page open and the list closed. This excerpt assumes the current directory contains the in-progress `browser.md`. Repeating it on the finished file would append another image.

```sh
rodney screenshot -w 560 -h 330 before.png
mdrun image browser.md '![Order 42 is ready for pickup with the packing list closed](before.png)'
```

Rodney creates the PNG. mdrun copies it beside the document with a generated name and appends this Markdown.

````markdown
```bash {image}
![Order 42 is ready for pickup with the packing list closed](before.png)
```

![Order 42 is ready for pickup with the packing list closed](c5c2eb7b-2026-12-13.png)
````

You can also write the Markdown yourself and supply the image file. Verification skips image blocks. Retake and review the pictures separately whenever the layout changes.
