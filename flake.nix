{
  description = "Tools for building Pass it on";

  # Holochain's official cache, so its tools are downloaded instead of compiled here.
  nixConfig = {
    extra-substituters = [ "https://holochain-ci.cachix.org" ];
    extra-trusted-public-keys = [ "holochain-ci.cachix.org-1:5IUSkZc0aoRS53rfkvH9Kid40NpyjwCMCzwRTXy+QN8=" ];
  };

  # The same version of the toolkit that src-tauri/Cargo.toml uses.
  inputs.runtime.url = "github:holochain/runtime-tauri/80c27fbf72851d9cdc0e4714f1bd4f4b20f20e75";

  outputs = { runtime, ... }: {
    devShells = builtins.mapAttrs
      (system: shells: {
        default = shells.tauriDev.overrideAttrs (old: {
          nativeBuildInputs = old.nativeBuildInputs
            ++ [ runtime.inputs.nixpkgs.legacyPackages.${system}.nodejs_22 ];
        });
        android = shells.default;
      })
      runtime.devShells;
  };
}
