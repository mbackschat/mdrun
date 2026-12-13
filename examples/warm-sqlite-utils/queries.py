"""Exact argument tuples shared by the recorder and the adapter's allowlist."""

QUERIES = tuple(
    ("rows", "event.db", "guests", *options, "--table")
    for options in (
        (),
        ("-c", "name", "-c", "city"),
        ("-c", "city", "-c", "name", "--order", "city"),
        ("-c", "name", "--order", "name desc"),
        ("-c", "name", "-c", "email"),
        ("-c", "email", "--order", "email"),
        ("-c", "name", "-c", "city", "--limit", "1"),
        ("-c", "name", "-c", "city", "--limit", "1", "--offset", "1"),
    )
)
