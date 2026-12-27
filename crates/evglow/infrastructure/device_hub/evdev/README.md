# evglow_infrastructure_device_hub_evdev

The port `DeviceHub` over evdev: it lists the devices below `/dev/input` and reads the strokes of a device as events of the kernel. A repeat of a pressed key is no stroke. The tests create virtual devices through `/dev/uinput` and emit only a button no program listens to.
