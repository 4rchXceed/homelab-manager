# Things I shouldn't forget to do
- [x] WHEN I IMPLEMENT THE SERVICE AGENT ASSIGN FEATURE, I NEED TO MAKE SURE TO UPDATE ALL DEPENDANT SERVICES (IP)
- [x] DON'T FORGET TO CALL `ServicesRepository.reload()` AFTER A CONFIG UPDATE
- [ ] Create a "switch" between Podman & Docker
- [x] TODO: Implement service *START*
- [x] TODO: Test config reload deeper
- [x] TODO: Load database's config from .yaml but load the actual config from a snapshot in the database that can be updated with config:reload:
  - On first start, load the generic config from .yaml and load an empty config to the database. Then, when the user updates the config, update the database and reload it from there.
- [x] TODO: Implement service deps for reloading (ip vars)
- [x] TODO: Make the api key in a "secret" file (instead of directly in the config): implementation of _env and _import directives in the config.yaml
- [ ] MAYBE: Remove the need to have a syntaxly valid config.yaml on startup, and only check it when the user tries to reload the config
- [x] When I finish the services:folder-sync command, make sure that the agents doesn't try to sync the folder on startup
## Bugs
- [x] If you modify the generators & a service, this service will be reloaded 2 times: the Vec in the reloader needs to have only unique elements
- [x] Put the agent on hold if an old keepalive of that same agent is still running (to avoid multiple agents running at the same time)
- [x] When a dependant service doesn't have any assigned agent, DO NOT regenerate it!!

## Things I want to add
- [ ] Instead of security:regenerate-certs, create a rotate command that will automatically send it to the agents
- [ ] A "troubleshooting utils" that works like generators, but instead of generating a config, it runs a command on the host machine (or inside a container) and returns the output. This would be useful for debugging issues with services.

## Unmade choices
- [ ] Should I do a "build" command that can build the services and can be called with service:build?

## Short overview TODO
P => Priority
- [ ] runtime config. P=1
- [ ] sync system. P=1
- [ ] backup system. P=2
- [ ] event system (was called "emergency procedure system" in the past). P=2
- [ ] Troubleshooting utils. P=2
- [ ] Load balencing system (options for nginx, and more... and maybe a custom user-defined one, probably via a config and pre-defined templates). P=3
- [ ] Health check system (services and agents). P=3

## Projects for backup / sync
https://github.com/rustic-rs/rustic -> backups
https://syncthing.net -> sync, the user will provide the creds & addr for the daemon
