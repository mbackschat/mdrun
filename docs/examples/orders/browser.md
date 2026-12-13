# Can the pickup desk see both items?

*2026-12-13T11:33:56Z by mdrun 0.1.0*
<!-- mdrun-id: f4f369d2-7cd2-4f15-8e56-db4e519f6851 -->

Follow the [browser setup](README.md#run-the-browser-example) before replay. The page loads the same [order](site/orders/42.json) as the [HTTP example](api.md). Open it and wait until the packing list control is visible.

```sh
rodney open http://127.0.0.1:8765/
```

```output
Pickup desk
```

```sh
rodney wait summary
```

```output
Element visible
```

The status should be visible immediately. The packing list should start closed.

```sh
rodney text "#status"
```

```output
Ready for pickup
```

```sh
rodney js 'document.querySelector("details").open'
```

```output
false
```

```bash {image}
![Order 42 is ready for pickup with the packing list closed](before.png)
```

![Order 42 is ready for pickup with the packing list closed](c5c2eb7b-2026-12-13.png)

Open the list and read the items inside the expanded section.

```sh
rodney click summary
```

```output
Clicked
```

```sh
rodney text "details[open] ul"
```

```output
Desk lamp
USB cable
```

```bash {image}
![The expanded packing list shows a desk lamp and a USB cable](after.png)
```

![The expanded packing list shows a desk lamp and a USB cable](8f4664c3-2026-12-13.png)

The list matches the two items in the order. The recorded text checks the names and order on replay. The pictures let a reviewer check spacing and legibility at capture time. Refresh them separately when the layout changes.
