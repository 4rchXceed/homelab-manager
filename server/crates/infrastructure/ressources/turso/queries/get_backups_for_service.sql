SELECT backup_config.id_str, last FROM backup_config
INNER JOIN service ON backup_config.service_id = service.id
WHERE service.id_str = ? AND service.disabled = FALSE;
