# Is order 42 ready for pickup?

*2026-12-13T11:33:52Z by mdrun 0.1.0*
<!-- mdrun-id: f45a0f05-1a98-485c-a4ac-021743c07053 -->

Start the [local example server](README.md#start-the-example-server) before replay. It serves a static order as JSON over HTTP. We can check a successful lookup and a missing order without a real account.

Read the response body and print the HTTP status on a separate line. The file ends with a newline. The curl options ignore personal settings, bypass proxies and keep the progress meter out of the recording.

```sh
curl -q --noproxy '*' -sS -w 'HTTP %{http_code}\n' \
  http://127.0.0.1:8765/orders/42.json
```

```output
{"id":42,"status":"Ready for pickup","items":["Desk lamp","USB cable"]}
HTTP 200
```

Order 42 is ready. Both the desk lamp and the cable belong on the packing list. What if we ask for order 99? Discard the server’s HTML error page and keep the status.

```sh
curl -q --noproxy '*' -sS -o /dev/null -w 'HTTP %{http_code}\n' \
  http://127.0.0.1:8765/orders/99.json
```

```output
HTTP 404
```

The missing order returns 404. Recording the status makes that distinction visible to mdrun even when curl exits successfully. Compare the [browser walkthrough](browser.md) with the same order.
