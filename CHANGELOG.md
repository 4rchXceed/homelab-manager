# Changelog

## How-it-works
As title: the *LAST* commit hash ! NOT THE CURRENT

... (before there was no changelog)
## LAST: 7f095b16d8719ed0a2aa841ce8e4de47df345af0 - Minor bugfixes + added IP-reload when deleting/unassign a service
Removed support for raiseNotFound, as this will make everything crash.
Added "cleanup" function for the variable providers + switch to cmd_context for cli_frontend
Added an entirely new configuration file: emergency procedures: allows actions to be executed when specific events are triggered

### Commit message: `- raiseNotFound removed on ip-type var-provider; + cleanup function for variable providers; ~ switched to cmd_context for cli_frontend [variable providers]; + emergency procedures system: allows actions to be executed when specific events are triggered`

## LAST: 0fbc8728a3760ccaee6fa453a397a576f612842b
Added support for python3.12 (required for py-spy profiling)
Added py-spy profiling script
Fixed a bug in server/src/protocol/agent.py:200 (After the fix, CPU usage decreased from 150% to 0.5%)

### Commit message: `+ support for python3.12; + py-spy profiling script; ~ fixed CPU usage bug in agent.py`

### Bugfixes childs commits:
- Forgot to rename Dockerfile to Dockerfile.dev back (LAST: 1864c3ab22a6e60bec65221bee355b6357ce5547)

## LAST: e03d0fdc515023de5771fa38262057f2dda61a44
~ Fixed 2 bugs: docker down+up instead of restart, and other small bugfixes
+ Added a new command: `var:set` to set a variable value from the CLI
+ Added a user variable dependency, so when a variable is changed, the dependent config will be regenerated automatically
+ You can now write _import in the json config file, which will import a dict or list from another json file (! supports http/https urls, disable with CFG_NO_WEB_IMPORT env var)
~ Migrated config files to jsonc format

### Commit message: `Fixed 2 bugs, added var:set command, added user variable dependencies, added _import support in json config files, migrated config files to jsonc format. See CHANGELOG.md for more details.`

## LAST: ace24868318d1d8543a81149610c314a0d759b25
~ Fixed a bug in the previous commit, _imports did not work at all (yeah, I know, I should have tested it before committing)
+ Added *some* (not all of them) tests. (YAY :) ). There: 1_test-service-basic 2_test-generator-1 3_test-generator-2 4_test-uservar-env
+ Added test base (py scripts + tearup shell script)
+ Sleepy rn it's 2 am tired of doing tests :(

### Commit message: `Fixed a bug in the previous commit, _imports did not work at all; Added some tests; Added test base;`

## LAST: 08d3d467182dfb959d3fabf9701493b164247277
~ Improved A LOT the test script
+ Added a .agent_state (STARTING | RUNNING) file to the agent
~ Fixed some bugs
+ Added tests:
  - test uservar (with input)
  - test with multiple servers (basic)
  - test with multiple servers (with ip variable)
  - test with multiple servers (with ip variable + changing ip so does the config)

### Commit message: `Improved test script; Added .agent_state file to agent; Fixed some bugs; Added tests for uservar and multiple servers. See CHANGELOG.md for more details.`

## LAST: 64c4769d179dbd21b3024212989edb482eb54ba6
~ Fixed a bug with config:reload (wasn't using jsonc + imports)
+ Added json5 dependency to tests
+ Added tests (for commands):
  - config:reload
  - config:regen
  - config:runtime (full test of runtime.json config)
~ Bugfixes + code improvements

### Commit message: `Fixed a bug with config:reload; Added json5 dependency to tests; Added tests for config:reload, config:regen, and config:runtime, bugfixes & code improvements. See CHANGELOG.md for more details.`

## LAST: 14403654bafc770816aeab2038efb86d6b2b85cf
~ Fixed a bug with list_services
- Removed unused .gitkeep files
+ Added tests (for commands):
  - exec:raw service <agent> restart
  - services:sync
  - config:emergency_proc reload (tests the emergency procedures system) !! only the shell action, but the 2 listeners
~ Improved test script
+ Switched server's docker image to python (*debian*)
~ Few other improvements / bugfixes / code improvements
! Finished tests (for now)

### Commit message: `~ Fixed a bug with list_services - Removed unused .gitkeep files + Added tests (for commands):   - exec:raw service <agent> restart   - services:sync   - config:emergency_proc reload (tests the emergency procedures system) !! only the shell action, but the 2 listeners ~ Improved test script + Switched server's docker image to python (*debian*) ~ Few other improvements / bugfixes / code improvements`

## LAST: 371e0d77af6535b7b4dcee50631a53be52f03012
+ Switched protocol from Socket to SSL Sockets
+ Added new client check: reverse_api_key, so the agent can verify the server's identity
+ Added new certificate file (server.crt) and key file (server.key) for the server (mandatory, and server.crt needs to be passed to the client)
+ Added new commands:
  - service:build -> `docker compose build` for a service
  - security:regen-cert -> regenerates the SSL certificate
+ Added new tests:
  - 16: test_service_build
  - 17: test_security_regen_cert
~ Small bugfixes
~ Updated diagrams to match new DB architecture
+ Added fileserverAuth / fileserver_auth config for client+server so the file server can be behind a password (TODO: make the fileserver https)


### Tests report:
Test 17 passed
Passed: 16/17
Failed: 1/17
Some tests failed
#### After bugfix:
Test 15 passed
Passed: 1/1
All tests passed

### Commit message: `New SSL security for socket communication, added certificate generation and client's server identity verification, added new commands: service:build, security:regen-cert, added new tests: test_service_build, test_security_regen_cert, small bugfixes, updated diagrams, Added fileserverAuth / fileserver_auth config for client+server, so the file server can be behind a password`

## LAST: 45febb8d41bbcdc299f5cb5581a7960e249d3687
~ Switched the file server to use HTTPS (via a reverse proxy written in pure Python)
~ Fixed a bug on cert check
- Removed static TODO list, and added a link to my Nextcloud shared folder

### Commit message: `~ Switched the file server to use HTTPS (via a reverse proxy written in pure Python) ~ Fixed a bug on cert check - Removed static TODO list, and added a link to my Nextcloud shared folder`

## LAST: a49e5aa652eb5e0e8fd4337a9974027d2e502740
~ Fixed file server, it was broken (the reverse proxy was not working properly)
+ Added new config: backups (in services, in config.jsonc)
+ Added new config: backupAssignments (in runtime.jsonc)
+ Added new backup system, which allows to backup files from the server to an agent
+ Added new config: storages (in servers, in config.jsonc)
+ Added new test:
  - test-full-backup (tests the backup system) on "full" mode

### Disclaimer
The backup system is not finished. I'm going to work on it tomorrow. Here what's not implemented yet:
- Incremental backups TESTS (implemented, never tested, probably broken)
- Restoring
- Commands
- A few other things

### Commit message: `~ Fixed file server, it was broken (the reverse proxy was not working properly) + Added new config: backups (in services, in config.jsonc) + Added new config: backupAssignments (in runtime.jsonc) + Added new backup system, which allows to backup files from the server to an agent + Added new config: storages (in servers, in config.jsonc) + Added new test: - test-full-backup (tests the backup system) on "full" mode`

## LAST: d99cdb307f0949980f3e60f20b7c9731efd13942
+ Added tests for incremental backups (test-incremental-backup)
+ Fixed A LOT of bugs in the backup system (incremental backups, full backups, etc)
+ Rewrote a lot of the backup system code, now it's way easier to read and understand
+ Added new commaand: `backup:create` to force-create a backup (full or incremental)
+ Added new command: `backup:restore` to restore a backup (full or incremental)
+ Added new command: `backup:list` to list all backups from a storage (full and incremental)
+ Added 4 tests: 
  - 21_test-full-backup-restore
  - 22_test-incremental-backup-restore
  - 19_test-incr-backup
  - 20_test-incr-backup-2
~ Few other things

### Commit message: `Added tests: 21_test-full-backup-restore, 22_test-incremental-backup-restore, 19_test-incr-backup, 20_test-incr-backup-2. Fixed A LOT of bugs in the backup system. Added new commands: backup:create, backup:restore, backup:list. Rewrote a big part of the backup system code. See CHANGELOG.md for more details.`

## LAST: 3bab629f99a1ed17d7f935d3c8745819e6ae6b82
+ New option: noBackupOnCreation
~ Bugfixes in backup
~ Tested (in private) a backup of entire nextcloud instance (with ~1GB of data). Worked
+ Added with_size option to backup:list command, so it will show the size of each backup
~ Fixed a bug in the config file generation (see before_regenerate in server/src/services/config_file.py)
~ Some other small bugfixes

### Backups TODO:
- Files permission
- Sync "backup" type

### Commit message: `New backup cfg option + bugfixes in backup system + with_size option t backup:osit + Fixed a bug in config file generation + Some other small bugfixes. See CHANGELOG.md for more details.`

## LAST: d1bf372c49032dca381e733808aa6bde079994fd
+ New config type (runtime.jsonc): syncs: allows to sync datas from a service to an agent
+ New tests: 23_test-service-sync, 24_test-service-full-sync
- Removed tests/configs/backups folder (was test datas)
+ Fixed some bugs.
+ New command: sync:full -> forces a full sync

### Disclaimer
The sync system is here, but I still need to implement the core functionality: when assigning a service to a new agent, it should automatically sync the data from the service to the agent. This is not implemented yet

### Commit message: `New runtime config type: syncs, 2 new tests: 23_test-service-sync, 24_test-service-full-sync, new command: sync:full, fixed some bugs. See CHANGELOG.md for more details.`

## LAST: ab2a6d5cf5a79c11625c30eb880c57abc996ff08
+ New commands:
  - backup:delete -> deletes a backup (with alot of confirmations)
  - var:get, var:list -> get a variable value, list all variables
+ Added file permission support to the backup system (so you can backup files with their permissions)
~ Modified some tests to also test the file permissions (for backup system)
~ Other small changes

### Commit message: `New commands: backup:delete, var:get, var:list. Added file permission support to the backup system. Modified some tests to also test the file permissions. Other small changes. See CHANGELOG.md for more details.`

## LAST: f448c0ef3dbff5d813ecc03cf6431b3d23aad963
Ok, this one is the V-E-R-Y big change.
Truth is, this project has a lot of bugs, and issues, so... I decided to rewrite the whole project... in RUST!
And good news: Apart from github inline suggestions, I will NOT Vibe-Code/use AI to do this rewrite, not like the other people (targeting Bun and Ladybird). I will WRITE IT MYSELF in Rust, so it will have good code quality.
This commit contains:
- The config loader in Rust.
- !! THE CONFIG LANGUAGE IS NOW YAML, NO LONGER JSONC XD
- Yeah... that's pretty much this commit.
Note: this commit is on the rust-rewrite branch, and will be merged to main when it's done.

### Commit message: `Rewriting the whole project in Rust (WITHOUT AI). See CHANGELOG.md for more details.`

## LAST: e3de20861066910c629fd3a844f1750e7a573c0c
Continued the Rust rewrite:
- Finished the config loader.
- Added some more unittests
- Added a REWRITE.md with notes / TODOs
- Added a "common lib" for the client/server communication, with SSL Support
  - Added a certificate generator for the server (self-signed)
  - Added the config
  - That's it
### Commit message: `Continued the Rust rewrite: client/server communication lib (1)`

## LAST: afa7f8398728e1fbb5a058ebf99c99b15bbf327f
Ok, so the "common lib" evolved into a full client/server communication library, with SSL support, and custom protocol creation. This commit contains:
- The common lib (client/server communication library)
- The server (with SSL support, and the config loader)
- The client (with SSL support, and the config loader)
- Custom message builder
- Custom handler builder
- etc.

### Commit message: `Continued the Rust rewrite: client/server communication lib (2)`

## LAST: 77b60a9aa71475f79312e6ebc22c35f39067801d
Ok, so I removed the lib 'cause it sucked for multithreading.
And for the rewrite, I wrote:
- Database system (diesel.rs, sqlite)
- Basic multi-thread-friendly agent struct
- Fixed the code to be more conventional

### Commit message: `Continued the Rust rewrite: Db + multi-thread-friendly agent struct + code improvements`

## LAST: 21937543744d8b6fb02c01ee31cc9167d9e0b63f
+ Added agent & net struct on server, which is multi-thread-friendly
+ Started coding the agent, with a new config type: ini!()
+ First connection between agent and server (with SSL support)

## LAST: d73d21bdab4c9bae1acace789411bba4741de066
+ Finished agent's first connection with the server (authentication)
+ Added log level for server
+ Added DB system for agent (simple JSON)

### Commit message: `Finished agent's connection + authentication`

## LAST: 09a3363f5babba6ef04ee70643abbccdf713147e
Ok man it's been the 2nd time I rewrite (almost) the whole project
+ Switched to clean architecture [rust] (only for the server, for now)
  - Only the basic agent features are implemented (connect)
What works:
- Agent connects to server
- Config load
- DB save
- TLS support
- That's it

### !! THIS IS NO LONGER A "RUST-REWRITE": IT'S ALMOST LIKE STARTING A WHOLE NEW PROJECT, BUT IT'S BETTER THIS WAY

### Commit message: `Switched to clean architecture`

## LAST: ee33048e4a3b0b8711b4d234a082666f2b641fe9
+ Added file sync via rclone (for the services folder). Details:
  + HTTP-to-HTTPS reverse proxy for rclone (so the agent can **SAFELY** download files from the server)
  + Added a "check-requirements" for the agent and the server
+ Some bugfixes

### Commit message: `rclone: file sync + http-to-https reverse proxy`

## LAST: 8045674b9f00d5b813f705f2a44c94d27d0ac670
+ Added "agent repository" with a InMemory DB (not permanent, since it contains sockets)
+ After alot of thinking, I decided to abandon the two configs (db and real config), to only use the real config, and the db will be used only for things managed by the server (like auto-generated stuff)

### Commit message: `Agent repsitory + removed a lot of stuff from the DB`

## LAST: 44f089a8cd9cbe33e86b02be71b74ce1b77fe47b
+ Added agent/server communication via message queues (server-side), and did a little bit of the work on the agent-side
+ Moved auth protocol to infra layer (server-side)
+ Did some other changes

Note: I will, but only when I have time, make the agent a clean architecture too, but for now I'll focus on the server-side.

## Commit messsage: `Recv & Send queues for server + Send queue for agent`

## LAST: b0d1f9a903286f5045f99b6b938557a33a900bf6
+ Added generator base
+ Added generator repository
+ Added service repository
+ Added backups_db & services_db
+ Bugfixes

### Commit message: `Added generator base, generator repository, service repository, backups_db & services_db + bugfixes`

## LAST: d64708f6b0a6357d443ad850e3e5718cc4207e8f
Added generator's code (server-side only)
+ Added generators code (server-side only, for now)
+ Added a service repository
+ Added two repositories: generator base repo & generator repo
~ From now on, commit messages will be the changelog

TODO: Bash generator + client-side code

## LAST: da879d8736f8dbec4a058a2cf61758fccbadaa1f
(Untested / Unfinished / WIP)
Added:
- UserContext: context for print / input
- A replace generator. TODO: TEST IT!
- A userVar db handler
- The generate config from server to agent

Started (not finished) the variables system

+ Updated generators and fixed bugs

## LAST: e8fa7d572620f02d150d2547b1d3fd9c2296e314
Tested / created:
- user var var provider
- string var provider

Tested:
- replace generator

TODO:
For now, the normal file is being replaced with the ".sample" at every generator, we need to replace it, and then run ALL generators: agent/src/services/generate.rs

## LAST: f43dc54de1818cd5632c68a8b53b4f9b16eb0a0d
Windows support + Copy sample file once per generation batch
New Windows support (may not maintain this over time)

Created new Agent-Server comm: CopySampleFile
Now samples are re-generated only once per generation *batch*

Added "--ignore-times" to rclone so updates work
Updated a little bit the config

## LAST: fcd5deac75a54c54cabfb30082c97c727bd3c7b6
Added proper unittest and integration tests architecture + started writing unittests

Fixed a bug in user var var provider default value

## LAST: 1a0222c08cd1c08b1b3684cf2e7e6cbc6538f7ea
- Added Unit Tests for:
  - Bash Generator
  - Generator Base Registry
  - Generator Registry
  - Replace Generator

## LAST: 166a75f14f0a9ac53e411a3a21a10faaeed3bff1
Added unittests for agents db and backups db

+ Started setup fn for services db

## LAST: 905f6803cabd5129e7523bfb3de158c265d9e537
Finished Turso DB unittests.

What was done:
- Services DB
- User Vars DB

## LAST: 65458b174dbcf7d8caa71cf73a46e3807adeae07
Finished agent repository + certgen unittests.

Decision: I will not write the integration tests now, but only when the project is finished, since a lot of things will change.

## LAST: 94aa3d0b00f3f5c113d3d90780864d7206e0e166
LICENSE + ip var provider
Added LICENSE (MIT)
Added ip var provider + unittests for it
Added unittests for `ServicesRepository.reload()`
Added usecases (& moved from services_repository):
- assign_service
- regenerate_service

## LAST: e376bc511485492c96c2031ac80f7648ed0c5b8d
Added the keepalive system.
Better handling if the agent is disconnected from the server (and vice versa)

## LAST: ebadb0a03c6997c2dcecf0872365ace799cb9b26
Added a CLI for the server (with socket support), and the base for the command system
- CLI frontend
- CLI client
- Command system (executer + registry)
- Added a test command: cli:test
- Bugfixes + code improvements

## LAST: 038d3fea8cc2111cdb16f3218f131b6d4330fab3
Added "Daemon" frontend + config reload system
- Added daemon frontend
- Added everything that goes with the Daemon
- Improved codebase + code quality
- Added command: config:reload (hot-reloads the config)

## LAST: 89f06fc124c1d615911a7bc66f555b16137dc7a8
Finished most of the config reload system + service:assign command
- Added the config difference system (to detect changes in the config)
- Added the config_db to store the old config (to compare with the new one)
- Added a new command: service:assign
- Added stricter mode for the Turso database: foreign keys are now enforced, and also strict typing
- Added a disable mode for agents / services when they are removed from the config

## LAST: 39ca64933a7050f3fb68f83117424ba76cbafa67
service:unassign command + unassign_service usecase + var dependencies for var providers
- Added a new command: service:unassign
- Added a new usecase: unassign_service
- Added var dependencies for the var providers
- Tester the reload system deeper (and fixed a lot of bugs)
- Bugfixes

## LAST: 0ae872156e664dee029557fc16907c789987949e
Wrote a YAML config schema for the server config + bugfixes
- Create a docs/schema.yaml -> full schema for the server's yaml config
- Fixed 'agent-keepalive' bug
- Fixed the no-host regeneration bug
See [My notes](NOTES.md)

## LAST: 226cc4620fdec112a07fdb4c591a5373a4ce5be5
Config is now reloaded only when the server runs and the config:reload command is ran. Made mandatory for all services to regenerate correctly when reloading the config

Update: now the server loads the database's config from the "new" .yaml and loads the actual config from a snapshot in the database that can be updated with config:reload: On first start, load the database's config (+ the cli socket path) from the "new" .yaml and load an empty config instead of the "new" one. Then, when the user updates the config, update the database and reload it from there.
- Added a new repository ConfigDb
- Other changes
Also now if a service regeneration fails it will stop the whole process, forcing the user to fix the issue before continuing. This is to avoid having a broken service while the rest of the services are working.

## LAST: 4757be60274f1da922ad6ae3f9e4452f0c65bb16
You can now use _env and _import directives in the config.yaml!
- Added a parameter for the dotenv path (so you can specify a custom path for the .env file)
- Added _env directive for the config.yaml (so you can use environment variables in the config.yaml)
- Added _import directive for the config.yaml (so you can import other .yaml files into the config.yaml)
- Splitted the yaml schema into multiple files (for better readability)
- Bugfixes + code improvements

## LAST: 8f76c3d369966e30e02b877de0a89282ef2d0390
Example homelab config + service start + unittests for config db
- Implemented service start
- Unittests for config db
- Added an example homelab with a fully-featured Nextcloud service (with a separate database)
- Bugfixes + code improvements

## LAST: 9e48ca6182df8cb86b6afe9a0e874ac90b6449f2
Bugfixes + Dirty service implementation
- Implemented a dirty service system: prevents moving a service to another agent if the service is dirty (half regenerated)
- Moved sql files into subfolders
- Bugfixes + code improvements

## LAST: 185279c4de9463678301ff43a06885a056c9bb6f
var:set var:get and var:list commands + services:folder-sync command
- The agents no longer sync the services folder on startup
- Added services:folder-sync command to sync the services folder on demand
- Added var:set command to set a variable value from the CLI
- Added var:get command to get a variable value from the CLI
- Added var:list command to list all variables from the CLI
- Bugfixes + code improvements

## LAST: b5ff50ca6fae9db041141297253569fef7181fc1
Added service:regenerate command + service:run command + homelab:info command + bugfixes
- Fixed a bug with .sample copy
- Added a new command: service:regenerate to regenerate a service on demand
- Added a new command: service:run that allows to run commands on a service (like the old exec:raw service command, but with a little bit more safety)
- Added a new command: homelab:info that gives an overview of the homelab (agents and services)
- Bugfixes + code improvements

## LAST: 1a576ed80f3503ce109ee7c1e0d2cfa5ee371daf
Added runtime config support with config:runtime
- Added a new config: runtime config -> allows the user to write down the assignments/state of the services and agents, and then apply it to the homelab with the config:runtime command
- Added a new command: config:runtime that allows to apply/dump the runtime config to/from the homelab
- Bugfixes + code improvements
