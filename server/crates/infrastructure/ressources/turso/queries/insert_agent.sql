INSERT INTO agent (id_str, reverse_api_key) VALUES (?, ?)
ON CONFLICT(id_str) DO UPDATE SET reverse_api_key = excluded.reverse_api_key, disabled = FALSE;
