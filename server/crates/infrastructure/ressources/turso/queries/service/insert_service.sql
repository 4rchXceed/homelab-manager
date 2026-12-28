INSERT INTO service (id_str) VALUES (?)
ON CONFLICT (id_str) DO UPDATE SET disabled = FALSE;
