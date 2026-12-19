// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use lightdm_settings::{parse_conf, user_session};

#[test]
fn parse_conf_extracts_user_session() {
    // Arrange
    let text = "[Seat:*]\nuser-session=xfce\ngreeter-session=lightdm-gtk-greeter\n";

    // Act
    let cfg = parse_conf(text);

    // Assert
    assert_eq!(user_session(&cfg), Some("xfce"));
}
