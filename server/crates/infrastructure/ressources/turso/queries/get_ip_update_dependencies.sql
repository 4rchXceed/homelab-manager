SELECT service.id_str, service.id
FROM ip_needs_update
INNER JOIN service ON ip_needs_update.service_updated_id = service.id
WHERE ip_needs_update.service_trigger_id = ? AND service.disabled = FALSE;
