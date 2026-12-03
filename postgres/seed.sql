-- Sample development menu. Existing rows with these IDs are preserved.
INSERT INTO menu (id, name, price) VALUES
    (1, 'Espresso', 2.00),
    (2, 'Americano', 2.50),
    (3, 'Latte', 3.00),
    (4, 'Cappuccino', 3.50)
ON CONFLICT (id) DO NOTHING;

SELECT setval(pg_get_serial_sequence('menu', 'id'), (SELECT MAX(id) FROM menu));
