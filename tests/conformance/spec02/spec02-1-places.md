# spec02 1.1·1.3·1.4: closed places (layer 2)

`adm_instances/` holds only declared places; a `yaml` place holds `<id>.yaml` and `<id>/` (`.yml` is an error);
a `jsonl` attachment folder holds only `<id>/`; OS·git meta files are ignored; an attachment folder without its
instance is a warning; folders outside the closed places are the open world.

`````console
$ adm check
? 1
→ model root [CWD] (found from cwd)
error adm_instances/Obs/loose.txt:1 undeclared-entry adm_instances/Obs/ holds only `<id>/` attachment folders of Obs
warning adm_instances/Obs/missing:1 orphan-attachment attachment folder `missing/` has no instance Obs/missing
error adm_instances/Stray:1 undeclared-entry adm_instances/ holds only declared Entity places: this folder is not one (move it outside adm_instances/)
error adm_instances/Trip/Bad_Folder:1 undeclared-entry `Bad_Folder/` is not an attachment folder `<id>/` of Trip
warning adm_instances/Trip/ghost:1 orphan-attachment attachment folder `ghost/` has no instance Trip/ghost
error adm_instances/Trip/kyoto.yml:1 undeclared-entry a yaml place holds only `<id>.yaml` files and `<id>/` folders: name it .yaml
error adm_instances/Trip/readme.txt:1 undeclared-entry a yaml place holds only `<id>.yaml` files and `<id>/` folders
error adm_instances/notes.md:1 undeclared-entry adm_instances/ holds only declared Entity places: this file is not one (move it outside adm_instances/)
error docs/decisions/draft.txt:1 undeclared-entry a markdown place holds only `<id>.md` files and `<id>/` folders
→ 7 errors, 2 warnings

`````
