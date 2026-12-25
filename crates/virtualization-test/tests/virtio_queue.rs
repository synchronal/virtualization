use std::sync::mpsc;

use virtualization::custom_virtio_devices::VirtioQueue;
use virtualization_test::{
  CustomDevice, CustomDeviceMachine, READ_HWRNG, assert_traps, custom_device_machine, fill_with_entropy, start,
};

#[test]
fn traps_off_its_device_queue() {
  assert_traps::<(CustomDeviceMachine, VirtioQueue)>(
    || {
      let (sender, receiver) = mpsc::channel();
      let machine = custom_device_machine(
        "virtio_queue_traps_off_its_device_queue",
        READ_HWRNG,
        CustomDevice {
          driver_ok: Box::new(move |device| {
            sender.send(device.queue(0).unwrap()).unwrap();
            String::new()
          }),
          ..CustomDevice::default()
        },
        |_| {},
      );

      start(&machine.queue, &machine.machine);
      (machine, receiver.recv().unwrap())
    },
    &[
      ("next_element", |(_, queue)| _ = queue.next_element()),
      ("queue_index", |(_, queue)| _ = queue.queue_index()),
      ("queue_size", |(_, queue)| _ = queue.queue_size()),
    ],
  );
}

#[test]
fn is_the_queue_an_element_came_from() {
  let machine = custom_device_machine(
    "is_the_queue_an_element_came_from",
    READ_HWRNG,
    CustomDevice {
      element: Box::new(|_, queue, element| {
        fill_with_entropy(element);
        format!("{}:{}", queue.queue_index(), queue.queue_size())
      }),
      ..CustomDevice::default()
    },
    |_| {},
  );

  start(&machine.queue, &machine.machine);

  assert_eq!(machine.event("element"), "0:256");
}

#[test]
fn a_clone_is_the_same_object() {
  let machine = custom_device_machine(
    "virtio_queue_a_clone_is_the_same_object",
    READ_HWRNG,
    CustomDevice {
      driver_ok: Box::new(|device| {
        let queue = device.queue(0).unwrap();

        (format!("{:?}", queue.clone()) == format!("{queue:?}")).to_string()
      }),
      ..CustomDevice::default()
    },
    |_| {},
  );

  start(&machine.queue, &machine.machine);

  assert_eq!(machine.event("driver_ok"), "true");
}

#[test]
fn debugs_as_its_description() {
  let machine = custom_device_machine(
    "virtio_queue_debugs_as_its_description",
    READ_HWRNG,
    CustomDevice {
      driver_ok: Box::new(|device| format!("{:?}", device.queue(0).unwrap())),
      ..CustomDevice::default()
    },
    |_| {},
  );

  start(&machine.queue, &machine.machine);

  assert!(machine.event("driver_ok").starts_with("<VZVirtioQueue: 0x"));
}
