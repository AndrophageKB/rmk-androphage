// Copyright 2027 Androphage Keyboards
// SPDX-License-Identifier: GPL-3.0-or-later

#![no_std]
#![no_main]

mod keymap;
mod matrix;

use embassy_executor::Spawner;
use embassy_nrf::{bind_interrupts, peripherals, spim, usb};
use embassy_nrf::twim::{self, Twim};
use rmk::futures::future::join3;
use rmk::run_all;
use static_cell::ConstStaticCell;

use keymap::{COL, ROW};
use matrix::IOExpMatrix;

bind_interrupts!(struct Irqs {
    CLOCK_POWER => usb::vbus_detect::InterruptHandler;
    SPIM3 => spim::InterruptHandler<peripherals::SPI3>;
    TWISPI0 => twim::InterruptHandler<peripherals::TWISPI0>;
    USBD => usb::InterruptHandler<peripherals::USBD>;
});

const USB_VID: u16 = 0xAD20;
const USB_PID: u16 = 0xFA6E;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_nrf::init(Default::default());

    // Set up SPI.
    let spi_config = spim::Config::default();
    let mut spi = spim::Spim::new(
        p.SPI3,
        Irqs,
        p.P0_07,
        p.P1_09,
        p.P0_12,
        spi_config);

    // Set up TWI (I2C).
    let twi_config = twim::Config::default();
    static RAM_BUFFER: ConstStaticCell<[u8; 16]> = {
        ConstStaticCell::new([0; 16])
    };
    let mut twi = Twim::new(
        p.TWISPI0,
        Irqs,
        p.P0_22,
        p.P1_00,
        twi_config,
        RAM_BUFFER.take()
    );

    let mut matrix = IOExpMatrix::<ROW, COL> {};

    join3(
        run_all!(matrix),
        keyboard.run(),
        usb_transport.run(),
    ).await()
}