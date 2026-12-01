use crate::games::yamb::advisor::{advise, summarize};
use crate::games::yamb::dice::from_faces;
use crate::games::yamb::score::{COLS, ROWS};
use crate::games::yamb::types::{Advice, Sheet, SheetSummary};

fn to_sheet(sheet: &[Vec<Option<i32>>]) -> Result<Sheet, String> {
    if sheet.len() != COLS || sheet.iter().any(|c| c.len() != ROWS) {
        return Err(format!("sheet must be {COLS} columns of {ROWS} cells"));
    }
    let mut out = [[None; ROWS]; COLS];
    for (c, col) in sheet.iter().enumerate() {
        for (r, &v) in col.iter().enumerate() {
            if v.is_some_and(|x| !(0..=80).contains(&x)) {
                return Err("cell value out of range".into());
            }
            out[c][r] = v;
        }
    }
    Ok(out)
}

fn valid_dice(d: &[u8], n: usize) -> bool {
    d.len() == n && d.iter().all(|x| (1..=6).contains(x))
}

#[tauri::command]
pub async fn yamb_advice(
    sheet: Vec<Vec<Option<i32>>>,
    white: Vec<u8>,
    colored: Vec<u8>,
    roll: u8,
) -> Result<Advice, String> {
    let sheet = to_sheet(&sheet)?;
    if !valid_dice(&white, 5) || !valid_dice(&colored, COLS) || !(1..=3).contains(&roll) {
        return Err("need 5 white dice, 4 colored dice (1-6) and roll 1-3".into());
    }
    let colored = [colored[0], colored[1], colored[2], colored[3]];
    tauri::async_runtime::spawn_blocking(move || advise(&sheet, &from_faces(&white), &colored, roll))
        .await
        .map_err(|e| format!("Task failed: {}", e))
}

#[tauri::command]
pub fn yamb_summary(sheet: Vec<Vec<Option<i32>>>) -> Result<SheetSummary, String> {
    Ok(summarize(&to_sheet(&sheet)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> Vec<Vec<Option<i32>>> {
        vec![vec![None; ROWS]; COLS]
    }

    #[tokio::test]
    async fn advice_for_fresh_sheet() {
        let a = yamb_advice(empty(), vec![6, 6, 6, 6, 2], vec![1, 6, 3, 4], 3).await.unwrap();
        assert_eq!(a.writes.len(), 48);
        assert!(a.holds.is_empty());
    }

    #[tokio::test]
    async fn rejects_bad_input() {
        assert!(yamb_advice(empty(), vec![7, 1, 1, 1, 1], vec![1, 1, 1, 1], 1).await.is_err());
        assert!(yamb_advice(vec![vec![None; 3]], vec![1; 5], vec![1; 4], 1).await.is_err());
    }

    #[test]
    fn summary_of_screenshot_sheet() {
        let mut s = empty();
        s[1][10] = Some(56);
        s[2][9] = Some(52);
        assert_eq!(yamb_summary(s).unwrap().total, 108);
    }
}
