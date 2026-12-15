# Things I shouldn't forget to do
- WHEN I IMPLEMENT THE SERVICE AGENT ASSIGN FEATURE, I NEED TO MAKE SURE TO UPDATE ALL DEPENDANT SERVICES (IP)
- DON'T FORGET TO CALL `ServicesRepository.reload()` AFTER A CONFIG UPDATE
- Create a "switch" between Podman & Docker
- TODO: Implement service *START*
- TODO: Implement no errors if a service is not found when reloading the cfg (to fix bad db state)
- TODO: Test config reload deeper
- TODO: Implement service deps for reloading (ip vars)
