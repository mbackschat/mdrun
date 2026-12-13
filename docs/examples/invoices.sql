WITH invoices(email, amount, paid) AS (
  VALUES ('ari@example.org', 40, 0),
         ('bea@example.org', 25, 1),
         ('ari@example.org', 15, 0),
         ('cam@example.org', 30, 0)
)
SELECT email, sum(amount) AS due
FROM invoices
WHERE paid = 0
GROUP BY email
ORDER BY email;
