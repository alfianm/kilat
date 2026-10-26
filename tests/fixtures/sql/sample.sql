-- Laporan pengguna aktif
CREATE TABLE users (
  id INTEGER PRIMARY KEY,
  name VARCHAR(255) NOT NULL,
  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

SELECT u.id, u.name, COUNT(o.id) AS orders
FROM users AS u
LEFT JOIN orders o ON o.user_id = u.id
WHERE u.name LIKE 'a%' AND u.id > 10
GROUP BY u.id, u.name
ORDER BY orders DESC
LIMIT 20;
