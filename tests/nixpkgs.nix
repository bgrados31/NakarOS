# The nixpkgs of flake.lock, on its own. Asking the flake for it (`getFlake (toString ./.)`) copies this whole folder into /nix/store each time
# something changes, with what has been built inside: more than 3 GB for each run of the tests.
let lock = builtins.fromJSON (builtins.readFile ../flake.lock);
in builtins.getFlake "github:NixOS/nixpkgs/${lock.nodes.${lock.nodes.root.inputs.nixpkgs}.locked.rev}"
