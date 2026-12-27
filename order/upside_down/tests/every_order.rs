use std::process::{Command, Output};

fn order(words: [&str; 3]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_order"))
        .args(words)
        .output()
        .unwrap()
}

fn you_owe(words: [&str; 3]) -> String {
    let output = order(words);
    let text = String::from_utf8(output.stdout).unwrap();
    text.trim().to_string()
}

#[test]
fn mugs_1_none_pickup() {
    assert_eq!(you_owe(["1", "none", "pickup"]), "You owe $10");
}

#[test]
fn mugs_1_none_slow() {
    assert_eq!(you_owe(["1", "none", "slow"]), "You owe $13");
}

#[test]
fn mugs_1_none_normal() {
    assert_eq!(you_owe(["1", "none", "normal"]), "You owe $15");
}

#[test]
fn mugs_1_none_fast() {
    assert_eq!(you_owe(["1", "none", "fast"]), "You owe $22");
}

#[test]
fn mugs_1_none_overnight() {
    assert_eq!(you_owe(["1", "none", "overnight"]), "You owe $35");
}

#[test]
fn mugs_1_save1_pickup() {
    assert_eq!(you_owe(["1", "SAVE1", "pickup"]), "You owe $9");
}

#[test]
fn mugs_1_save1_slow() {
    assert_eq!(you_owe(["1", "SAVE1", "slow"]), "You owe $12");
}

#[test]
fn mugs_1_save1_normal() {
    assert_eq!(you_owe(["1", "SAVE1", "normal"]), "You owe $14");
}

#[test]
fn mugs_1_save1_fast() {
    assert_eq!(you_owe(["1", "SAVE1", "fast"]), "You owe $21");
}

#[test]
fn mugs_1_save1_overnight() {
    assert_eq!(you_owe(["1", "SAVE1", "overnight"]), "You owe $34");
}

#[test]
fn mugs_1_save5_pickup() {
    assert_eq!(you_owe(["1", "SAVE5", "pickup"]), "You owe $5");
}

#[test]
fn mugs_1_save5_slow() {
    assert_eq!(you_owe(["1", "SAVE5", "slow"]), "You owe $8");
}

#[test]
fn mugs_1_save5_normal() {
    assert_eq!(you_owe(["1", "SAVE5", "normal"]), "You owe $10");
}

#[test]
fn mugs_1_save5_fast() {
    assert_eq!(you_owe(["1", "SAVE5", "fast"]), "You owe $17");
}

#[test]
fn mugs_1_save5_overnight() {
    assert_eq!(you_owe(["1", "SAVE5", "overnight"]), "You owe $30");
}

#[test]
fn mugs_1_half_pickup() {
    assert_eq!(you_owe(["1", "HALF", "pickup"]), "You owe $5");
}

#[test]
fn mugs_1_half_slow() {
    assert_eq!(you_owe(["1", "HALF", "slow"]), "You owe $8");
}

#[test]
fn mugs_1_half_normal() {
    assert_eq!(you_owe(["1", "HALF", "normal"]), "You owe $10");
}

#[test]
fn mugs_1_half_fast() {
    assert_eq!(you_owe(["1", "HALF", "fast"]), "You owe $17");
}

#[test]
fn mugs_1_half_overnight() {
    assert_eq!(you_owe(["1", "HALF", "overnight"]), "You owe $30");
}

#[test]
fn mugs_1_free_pickup() {
    assert_eq!(you_owe(["1", "FREE", "pickup"]), "You owe $0");
}

#[test]
fn mugs_1_free_slow() {
    assert_eq!(you_owe(["1", "FREE", "slow"]), "You owe $3");
}

#[test]
fn mugs_1_free_normal() {
    assert_eq!(you_owe(["1", "FREE", "normal"]), "You owe $5");
}

#[test]
fn mugs_1_free_fast() {
    assert_eq!(you_owe(["1", "FREE", "fast"]), "You owe $12");
}

#[test]
fn mugs_1_free_overnight() {
    assert_eq!(you_owe(["1", "FREE", "overnight"]), "You owe $25");
}

#[test]
fn mugs_2_none_pickup() {
    assert_eq!(you_owe(["2", "none", "pickup"]), "You owe $20");
}

#[test]
fn mugs_2_none_slow() {
    assert_eq!(you_owe(["2", "none", "slow"]), "You owe $23");
}

#[test]
fn mugs_2_none_normal() {
    assert_eq!(you_owe(["2", "none", "normal"]), "You owe $25");
}

#[test]
fn mugs_2_none_fast() {
    assert_eq!(you_owe(["2", "none", "fast"]), "You owe $32");
}

#[test]
fn mugs_2_none_overnight() {
    assert_eq!(you_owe(["2", "none", "overnight"]), "You owe $45");
}

#[test]
fn mugs_2_save1_pickup() {
    assert_eq!(you_owe(["2", "SAVE1", "pickup"]), "You owe $19");
}

#[test]
fn mugs_2_save1_slow() {
    assert_eq!(you_owe(["2", "SAVE1", "slow"]), "You owe $22");
}

#[test]
fn mugs_2_save1_normal() {
    assert_eq!(you_owe(["2", "SAVE1", "normal"]), "You owe $24");
}

#[test]
fn mugs_2_save1_fast() {
    assert_eq!(you_owe(["2", "SAVE1", "fast"]), "You owe $31");
}

#[test]
fn mugs_2_save1_overnight() {
    assert_eq!(you_owe(["2", "SAVE1", "overnight"]), "You owe $44");
}

#[test]
fn mugs_2_save5_pickup() {
    assert_eq!(you_owe(["2", "SAVE5", "pickup"]), "You owe $15");
}

#[test]
fn mugs_2_save5_slow() {
    assert_eq!(you_owe(["2", "SAVE5", "slow"]), "You owe $18");
}

#[test]
fn mugs_2_save5_normal() {
    assert_eq!(you_owe(["2", "SAVE5", "normal"]), "You owe $20");
}

#[test]
fn mugs_2_save5_fast() {
    assert_eq!(you_owe(["2", "SAVE5", "fast"]), "You owe $27");
}

#[test]
fn mugs_2_save5_overnight() {
    assert_eq!(you_owe(["2", "SAVE5", "overnight"]), "You owe $40");
}

#[test]
fn mugs_2_half_pickup() {
    assert_eq!(you_owe(["2", "HALF", "pickup"]), "You owe $10");
}

#[test]
fn mugs_2_half_slow() {
    assert_eq!(you_owe(["2", "HALF", "slow"]), "You owe $13");
}

#[test]
fn mugs_2_half_normal() {
    assert_eq!(you_owe(["2", "HALF", "normal"]), "You owe $15");
}

#[test]
fn mugs_2_half_fast() {
    assert_eq!(you_owe(["2", "HALF", "fast"]), "You owe $22");
}

#[test]
fn mugs_2_half_overnight() {
    assert_eq!(you_owe(["2", "HALF", "overnight"]), "You owe $35");
}

#[test]
fn mugs_2_free_pickup() {
    assert_eq!(you_owe(["2", "FREE", "pickup"]), "You owe $0");
}

#[test]
fn mugs_2_free_slow() {
    assert_eq!(you_owe(["2", "FREE", "slow"]), "You owe $3");
}

#[test]
fn mugs_2_free_normal() {
    assert_eq!(you_owe(["2", "FREE", "normal"]), "You owe $5");
}

#[test]
fn mugs_2_free_fast() {
    assert_eq!(you_owe(["2", "FREE", "fast"]), "You owe $12");
}

#[test]
fn mugs_2_free_overnight() {
    assert_eq!(you_owe(["2", "FREE", "overnight"]), "You owe $25");
}

#[test]
fn mugs_3_none_pickup() {
    assert_eq!(you_owe(["3", "none", "pickup"]), "You owe $30");
}

#[test]
fn mugs_3_none_slow() {
    assert_eq!(you_owe(["3", "none", "slow"]), "You owe $33");
}

#[test]
fn mugs_3_none_normal() {
    assert_eq!(you_owe(["3", "none", "normal"]), "You owe $35");
}

#[test]
fn mugs_3_none_fast() {
    assert_eq!(you_owe(["3", "none", "fast"]), "You owe $42");
}

#[test]
fn mugs_3_none_overnight() {
    assert_eq!(you_owe(["3", "none", "overnight"]), "You owe $55");
}

#[test]
fn mugs_3_save1_pickup() {
    assert_eq!(you_owe(["3", "SAVE1", "pickup"]), "You owe $29");
}

#[test]
fn mugs_3_save1_slow() {
    assert_eq!(you_owe(["3", "SAVE1", "slow"]), "You owe $32");
}

#[test]
fn mugs_3_save1_normal() {
    assert_eq!(you_owe(["3", "SAVE1", "normal"]), "You owe $34");
}

#[test]
fn mugs_3_save1_fast() {
    assert_eq!(you_owe(["3", "SAVE1", "fast"]), "You owe $41");
}

#[test]
fn mugs_3_save1_overnight() {
    assert_eq!(you_owe(["3", "SAVE1", "overnight"]), "You owe $54");
}

#[test]
fn mugs_3_save5_pickup() {
    assert_eq!(you_owe(["3", "SAVE5", "pickup"]), "You owe $25");
}

#[test]
fn mugs_3_save5_slow() {
    assert_eq!(you_owe(["3", "SAVE5", "slow"]), "You owe $28");
}

#[test]
fn mugs_3_save5_normal() {
    assert_eq!(you_owe(["3", "SAVE5", "normal"]), "You owe $30");
}

#[test]
fn mugs_3_save5_fast() {
    assert_eq!(you_owe(["3", "SAVE5", "fast"]), "You owe $37");
}

#[test]
fn mugs_3_save5_overnight() {
    assert_eq!(you_owe(["3", "SAVE5", "overnight"]), "You owe $50");
}

#[test]
fn mugs_3_half_pickup() {
    assert_eq!(you_owe(["3", "HALF", "pickup"]), "You owe $15");
}

#[test]
fn mugs_3_half_slow() {
    assert_eq!(you_owe(["3", "HALF", "slow"]), "You owe $18");
}

#[test]
fn mugs_3_half_normal() {
    assert_eq!(you_owe(["3", "HALF", "normal"]), "You owe $20");
}

#[test]
fn mugs_3_half_fast() {
    assert_eq!(you_owe(["3", "HALF", "fast"]), "You owe $27");
}

#[test]
fn mugs_3_half_overnight() {
    assert_eq!(you_owe(["3", "HALF", "overnight"]), "You owe $40");
}

#[test]
fn mugs_3_free_pickup() {
    assert_eq!(you_owe(["3", "FREE", "pickup"]), "You owe $0");
}

#[test]
fn mugs_3_free_slow() {
    assert_eq!(you_owe(["3", "FREE", "slow"]), "You owe $3");
}

#[test]
fn mugs_3_free_normal() {
    assert_eq!(you_owe(["3", "FREE", "normal"]), "You owe $5");
}

#[test]
fn mugs_3_free_fast() {
    assert_eq!(you_owe(["3", "FREE", "fast"]), "You owe $12");
}

#[test]
fn mugs_3_free_overnight() {
    assert_eq!(you_owe(["3", "FREE", "overnight"]), "You owe $25");
}

#[test]
fn mugs_9_none_pickup() {
    assert_eq!(you_owe(["9", "none", "pickup"]), "You owe $90");
}

#[test]
fn mugs_9_none_slow() {
    assert_eq!(you_owe(["9", "none", "slow"]), "You owe $93");
}

#[test]
fn mugs_9_none_normal() {
    assert_eq!(you_owe(["9", "none", "normal"]), "You owe $95");
}

#[test]
fn mugs_9_none_fast() {
    assert_eq!(you_owe(["9", "none", "fast"]), "You owe $102");
}

#[test]
fn mugs_9_none_overnight() {
    assert_eq!(you_owe(["9", "none", "overnight"]), "You owe $115");
}

#[test]
fn mugs_9_save1_pickup() {
    assert_eq!(you_owe(["9", "SAVE1", "pickup"]), "You owe $89");
}

#[test]
fn mugs_9_save1_slow() {
    assert_eq!(you_owe(["9", "SAVE1", "slow"]), "You owe $92");
}

#[test]
fn mugs_9_save1_normal() {
    assert_eq!(you_owe(["9", "SAVE1", "normal"]), "You owe $94");
}

#[test]
fn mugs_9_save1_fast() {
    assert_eq!(you_owe(["9", "SAVE1", "fast"]), "You owe $101");
}

#[test]
fn mugs_9_save1_overnight() {
    assert_eq!(you_owe(["9", "SAVE1", "overnight"]), "You owe $114");
}

#[test]
fn mugs_9_save5_pickup() {
    assert_eq!(you_owe(["9", "SAVE5", "pickup"]), "You owe $85");
}

#[test]
fn mugs_9_save5_slow() {
    assert_eq!(you_owe(["9", "SAVE5", "slow"]), "You owe $88");
}

#[test]
fn mugs_9_save5_normal() {
    assert_eq!(you_owe(["9", "SAVE5", "normal"]), "You owe $90");
}

#[test]
fn mugs_9_save5_fast() {
    assert_eq!(you_owe(["9", "SAVE5", "fast"]), "You owe $97");
}

#[test]
fn mugs_9_save5_overnight() {
    assert_eq!(you_owe(["9", "SAVE5", "overnight"]), "You owe $110");
}

#[test]
fn mugs_9_half_pickup() {
    assert_eq!(you_owe(["9", "HALF", "pickup"]), "You owe $45");
}

#[test]
fn mugs_9_half_slow() {
    assert_eq!(you_owe(["9", "HALF", "slow"]), "You owe $48");
}

#[test]
fn mugs_9_half_normal() {
    assert_eq!(you_owe(["9", "HALF", "normal"]), "You owe $50");
}

#[test]
fn mugs_9_half_fast() {
    assert_eq!(you_owe(["9", "HALF", "fast"]), "You owe $57");
}

#[test]
fn mugs_9_half_overnight() {
    assert_eq!(you_owe(["9", "HALF", "overnight"]), "You owe $70");
}

#[test]
fn mugs_9_free_pickup() {
    assert_eq!(you_owe(["9", "FREE", "pickup"]), "You owe $0");
}

#[test]
fn mugs_9_free_slow() {
    assert_eq!(you_owe(["9", "FREE", "slow"]), "You owe $3");
}

#[test]
fn mugs_9_free_normal() {
    assert_eq!(you_owe(["9", "FREE", "normal"]), "You owe $5");
}

#[test]
fn mugs_9_free_fast() {
    assert_eq!(you_owe(["9", "FREE", "fast"]), "You owe $12");
}

#[test]
fn mugs_9_free_overnight() {
    assert_eq!(you_owe(["9", "FREE", "overnight"]), "You owe $25");
}

#[test]
fn mugs_10_none_pickup() {
    assert_eq!(you_owe(["10", "none", "pickup"]), "You owe $80");
}

#[test]
fn mugs_10_none_slow() {
    assert_eq!(you_owe(["10", "none", "slow"]), "You owe $83");
}

#[test]
fn mugs_10_none_normal() {
    assert_eq!(you_owe(["10", "none", "normal"]), "You owe $85");
}

#[test]
fn mugs_10_none_fast() {
    assert_eq!(you_owe(["10", "none", "fast"]), "You owe $92");
}

#[test]
fn mugs_10_none_overnight() {
    assert_eq!(you_owe(["10", "none", "overnight"]), "You owe $105");
}

#[test]
fn mugs_10_save1_pickup() {
    assert_eq!(you_owe(["10", "SAVE1", "pickup"]), "You owe $79");
}

#[test]
fn mugs_10_save1_slow() {
    assert_eq!(you_owe(["10", "SAVE1", "slow"]), "You owe $82");
}

#[test]
fn mugs_10_save1_normal() {
    assert_eq!(you_owe(["10", "SAVE1", "normal"]), "You owe $84");
}

#[test]
fn mugs_10_save1_fast() {
    assert_eq!(you_owe(["10", "SAVE1", "fast"]), "You owe $91");
}

#[test]
fn mugs_10_save1_overnight() {
    assert_eq!(you_owe(["10", "SAVE1", "overnight"]), "You owe $104");
}

#[test]
fn mugs_10_save5_pickup() {
    assert_eq!(you_owe(["10", "SAVE5", "pickup"]), "You owe $75");
}

#[test]
fn mugs_10_save5_slow() {
    assert_eq!(you_owe(["10", "SAVE5", "slow"]), "You owe $78");
}

#[test]
fn mugs_10_save5_normal() {
    assert_eq!(you_owe(["10", "SAVE5", "normal"]), "You owe $80");
}

#[test]
fn mugs_10_save5_fast() {
    assert_eq!(you_owe(["10", "SAVE5", "fast"]), "You owe $87");
}

#[test]
fn mugs_10_save5_overnight() {
    assert_eq!(you_owe(["10", "SAVE5", "overnight"]), "You owe $100");
}

#[test]
fn mugs_10_half_pickup() {
    assert_eq!(you_owe(["10", "HALF", "pickup"]), "You owe $40");
}

#[test]
fn mugs_10_half_slow() {
    assert_eq!(you_owe(["10", "HALF", "slow"]), "You owe $43");
}

#[test]
fn mugs_10_half_normal() {
    assert_eq!(you_owe(["10", "HALF", "normal"]), "You owe $45");
}

#[test]
fn mugs_10_half_fast() {
    assert_eq!(you_owe(["10", "HALF", "fast"]), "You owe $52");
}

#[test]
fn mugs_10_half_overnight() {
    assert_eq!(you_owe(["10", "HALF", "overnight"]), "You owe $65");
}

#[test]
fn mugs_10_free_pickup() {
    assert_eq!(you_owe(["10", "FREE", "pickup"]), "You owe $0");
}

#[test]
fn mugs_10_free_slow() {
    assert_eq!(you_owe(["10", "FREE", "slow"]), "You owe $3");
}

#[test]
fn mugs_10_free_normal() {
    assert_eq!(you_owe(["10", "FREE", "normal"]), "You owe $5");
}

#[test]
fn mugs_10_free_fast() {
    assert_eq!(you_owe(["10", "FREE", "fast"]), "You owe $12");
}

#[test]
fn mugs_10_free_overnight() {
    assert_eq!(you_owe(["10", "FREE", "overnight"]), "You owe $25");
}
