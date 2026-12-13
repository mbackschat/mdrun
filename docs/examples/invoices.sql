WITH invoices(email, amount, paid) AS (
  VALUES ('alice@example.org', 40, 0),
         ('bob@example.org', 25, 1),
         ('alice@example.org', 15, 0),
         ('martin@example.org', 30, 0)
)
SELECT email, sum(amount) AS due
FROM invoices
WHERE paid = 0
GROUP BY email
ORDER BY email;
