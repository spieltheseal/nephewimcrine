/*
By: <K. Smith>
Date: 2026-03-09
Program Details: <GUI program for calculating the price of products selected by the shopper and the tax on the products.>
*/

mod modules;

use macroquad::{prelude::*, text};
use crate::modules::label::Label;
use crate::modules::text_input::TextInput;
use crate::modules::text_button::TextButton;

//                                                  :>
/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "Seele and Omura's Heist Store".to_string(),
        window_width: 700,
        window_height: 650,
        fullscreen: false,
        high_dpi: true,
        window_resizable: false,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut exitbtn = TextButton::new(
        600.0,
        550.0,
        50.0,
        50.0,
        "X",
        RED,
        ORANGE,
        30
    );
    exitbtn.with_round(10.0);
    let mut numberinput1 = TextInput::new(350.0, 50.0, 50.0, 50.0, 25.0);
      numberinput1.set_prompt("0");
        numberinput1.set_prompt_color(DARKGRAY);
    let mut numberinput2 = TextInput::new(350.0, 112.5, 50.0, 50.0, 25.0);
      numberinput2.set_prompt("0");
        numberinput2.set_prompt_color(DARKGRAY);
    let mut numberinput3 = TextInput::new(350.0, 175.0, 50.0, 50.0, 25.0);
      numberinput3.set_prompt("0");
        numberinput3.set_prompt_color(DARKGRAY);
    let mut numberinput4 = TextInput::new(350.0, 237.5, 50.0, 50.0, 25.0);
      numberinput4.set_prompt("0");
        numberinput4.set_prompt_color(DARKGRAY);
    let mut numberinput5 = TextInput::new(350.0, 300.0, 50.0, 50.0, 25.0);
      numberinput5.set_prompt("0");
        numberinput5.set_prompt_color(DARKGRAY);
    let mut customerinput: TextInput = TextInput::new(450.0, 50.0, 200.0, 50.0, 25.0);
        customerinput.set_prompt("customer gave:");
        customerinput.set_prompt_color(DARKGRAY);
        let mut item1 = Label::new("Lock Pick     $15.99", 55.0, 87.0, 30);
        let mut item2 = Label::new("Bolt Cutters  $49.99", 55.0, 149.5, 30);
        let mut item3 = Label::new("ECM Jammer   $149.99", 55.0, 212.0, 30);
        let mut item4 = Label::new("Zip Ties x10   $9.99", 55.0, 274.5, 30);
        let mut item5 = Label::new("Medical Kit   $29.99", 55.0, 337.0, 30);
        let mut totalbeforetax: Label = Label::new("Total Before Tax: $0.00", 55.0, 437.0, 30);
        let mut taxes: Label = Label::new("Tax: $0.00", 55.0, 512.5, 30);
        let mut totalaftax: Label = Label::new("Total After Tax: $0.00", 55.0, 587.5, 30);
        let mut changedue: Label = Label::new("Change Due: $0.00", 455.0, 186.0, 30);
        changedue.with_border(BLACK, 2.0);
        item1.with_border(BLACK, 2.0);
        item2.with_border(BLACK, 2.0);
        item3.with_border(BLACK, 2.0);
        item4.with_border(BLACK, 2.0);
        item5.with_border(BLACK, 2.0);
        totalbeforetax.with_border(BLACK, 2.0);
        taxes.with_border(BLACK, 2.0);
        totalaftax.with_border(BLACK, 2.0);

        item1.with_round(10.0);
        item2.with_round(10.0);
        item3.with_round(10.0);
        item4.with_round(10.0);
        item5.with_round(10.0);
        totalbeforetax.with_round(10.0);
        taxes.with_round(10.0);
        totalaftax.with_round(10.0);
        changedue.with_round(10.0);

    loop {
        clear_background(WHITE);
      
        if exitbtn.click() {
            std::process::exit(0);
        }
        numberinput1.draw();
        numberinput2.draw();
        numberinput3.draw();
        numberinput4.draw();
        numberinput5.draw();
            let numberinput1 = numberinput1.get_text();
            let numberinput2 = numberinput2.get_text();
            let numberinput3 = numberinput3.get_text();
            let numberinput4 = numberinput4.get_text();
            let numberinput5 = numberinput5.get_text();
            let cost1: f64 = numberinput1.trim().parse().unwrap_or_else(|_err| { 0.0 });
            let cost2: f64 = numberinput2.trim().parse().unwrap_or_else(|_err| { 0.0 });
            let cost3: f64 = numberinput3.trim().parse().unwrap_or_else(|_err| { 0.0 });
            let cost4: f64 = numberinput4.trim().parse().unwrap_or_else(|_err| { 0.0 });
            let cost5: f64 = numberinput5.trim().parse().unwrap_or_else(|_err| { 0.0 });
            let totalbeforetaxes: f64 = (cost1 * 15.99) + (cost2 * 49.99) + (cost3 * 149.99) + (cost4 * 9.99) + (cost5 * 29.99);   
            let tax: f64 = totalbeforetaxes * 0.13;    
            let totalaftertax: f64 = totalbeforetaxes + tax;
            let customerpayment: f64 = customerinput.get_text().trim().parse().unwrap_or_else(|_err| { 0.0 });
            let changeduevalue: f64 = customerpayment - totalaftertax;
        totalbeforetax.set_text(format!("Total Before Tax: ${:.2}", totalbeforetaxes));
        taxes.set_text(format!("Tax: ${:.2}", tax));
        totalaftax.set_text(format!("Total After Tax: ${:.2}", totalaftertax));
        changedue.set_text(format!("Due: ${:.2}", changeduevalue));
        item1.draw();
        item2.draw();
        item3.draw();
        item4.draw();
        item5.draw();
        totalbeforetax.draw();
        taxes.draw();
        totalaftax.draw();
        customerinput.draw();
        changedue.draw();
        next_frame().await;
    }
}   



