{
  name = "evglow_infrastructure_device_hub_evdev";
  check = _: {
    kernelModules = [
      "evdev"
      "uinput"
    ];
  };
}
