# module

The check `module` of the flake. It evaluates the NixOS module on a host that sets its options, reads
the generated config, and proves that the wrapped program accepts it: the program reads the config,
finds no input device in the sandbox and says so. It refuses a module whose config the program does
not understand.
