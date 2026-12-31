// Copyright 2027 Androphage Keyboards
// SPDX-License-Identifier: GPL-3.0-or-later

use embassy_nrf::twim::Twim;
use rmk::event::KeyboardEvent;
use rmk::macros::input_device;
use rmk::matrix::{MatrixTrait};

const LEFT_ADDRESS: u8 = 0x20;
const RIGHT_ADDRESS: u8 = 0x21;

const REG_INPUT0: u8 = 0x00;
const REG_OUTPUT1: u8 = 0x03;
const REG_CONFIG0: u8 = 0x06;
const REG_CONFIG1: u8 = 0x07;

const PORT_ALL_HIGH: u8 = 0xFF;

#[input_device(publish = KeyboardEvent)]
pub struct IOExpMatrix<const ROW: usize, const COL: usize> {}

impl<const ROW: usize, const COL: usize> IOExpMatrix<ROW, COL> {
    async fn read_keyboard_event(&mut self) -> KeyboardEvent {}
}

impl<const ROW: usize, const COL: usize> MatrixTrait<ROW, COL> for IOExpMatrix<ROW, COL> {
    // With the `async_matrix` feature, implement `wait_for_key()` here
     fn wait_for_key(&mut self) -> impl Future<Output = ()> {

    }
}

/// Program PORT0 as inputs, PORT1 as outputs, and idle the rows high.
fn configure_half(i2c: &mut Twim<'static>, address: u8) -> bool {
    let config: [[u8; 2]; 3] = [
        [REG_CONFIG0, 0xFF],
        [REG_CONFIG1, 0x00],
        [REG_OUTPUT1, PORT_ALL_HIGH],
    ];

    for cmd in config {
        if i2c.blocking_write(address, &cmd).is_err() {
            return false;
        }
    }

    // A read is the probe QMK uses: an absent expander NACKs here.
    let mut sample = [0u8; 1];
    i2c.blocking_write_read(address, &[REG_INPUT0], &mut sample)
        .is_ok()
}
