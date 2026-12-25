use dispatch2::{DispatchQueue, DispatchRetained};
use virtualization::{
  CGSize, GraphicsDevice, GraphicsDisplay, MacGraphicsDevice, MacGraphicsDeviceConfiguration, MacGraphicsDisplay,
  MacGraphicsDisplayConfiguration, VirtualMachine,
};
use virtualization_test::{assert_traps, macos_machine, on_queue, taken_off_queue};

/// A macOS machine with one display, 1920 by 1080 at 80 pixels per inch.
fn machine(name: &str) -> (DispatchRetained<DispatchQueue>, VirtualMachine) {
  macos_machine(name, |configuration| {
    let device = MacGraphicsDeviceConfiguration::new().unwrap();

    device.set_displays(&[&MacGraphicsDisplayConfiguration::new(1920, 1080, 80).unwrap()]);
    configuration.set_graphics_devices(&[&device]);
  })
}

/// `machine`'s display. Call it on the machine's queue.
fn display(machine: &VirtualMachine) -> MacGraphicsDisplay {
  let devices = machine.graphics_devices::<MacGraphicsDevice>();

  devices[0]
    .as_ref()
    .unwrap()
    .displays::<MacGraphicsDisplay>()
    .remove(0)
    .unwrap()
}

/// Runs `check` on the display of a `machine`, on its queue and not started.
fn with_display(name: &str, check: impl FnOnce(&MacGraphicsDisplay) + Send) {
  let (queue, machine) = machine(name);

  on_queue(&queue, || check(&display(&machine)));
}

/// Covers only what `MacGraphicsDisplay` adds. `virtio_graphics_scanout` covers
/// the methods common to all displays.
#[test]
fn traps_off_its_machines_queue() {
  assert_traps::<(VirtualMachine, MacGraphicsDisplay)>(
    || {
      let (queue, machine) = machine("mac_graphics_display_traps_off_its_machines_queue");
      let display = taken_off_queue(&queue, || display(&machine));

      (machine, display)
    },
    &[("pixels_per_inch", |(_, display)| _ = display.pixels_per_inch())],
  );
}

#[test]
fn has_the_pixels_per_inch_of_its_configuration() {
  with_display("has_the_pixels_per_inch_of_its_configuration", |display| {
    assert_eq!(display.pixels_per_inch(), 80);
  });
}

#[test]
fn has_the_size_of_its_configuration() {
  with_display("mac_graphics_display_has_the_size_of_its_configuration", |display| {
    assert_eq!(
      display.size_in_pixels(),
      CGSize {
        width: 1920.0,
        height: 1080.0
      }
    );
  });
}

#[test]
fn a_clone_is_the_same_object() {
  with_display("mac_graphics_display_a_clone_is_the_same_object", |display| {
    assert_eq!(format!("{:?}", display.clone()), format!("{display:?}"));
  });
}

#[test]
fn debugs_as_its_description() {
  with_display("mac_graphics_display_debugs_as_its_description", |display| {
    assert!(format!("{display:?}").starts_with("<VZMacGraphicsDisplay: 0x"));
  });
}
