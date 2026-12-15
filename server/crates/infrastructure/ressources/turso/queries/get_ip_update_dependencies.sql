SELECT service.id_str, service.id
FROM ip_needs_update
INNER JOIN service ON ip_needs_update.service_updated_id = service.id AND service.disabled = FALSE
WHERE ip_needs_update.service_trigger_id = ?;
