#[derive(Clone)]
struct StudentCase {
    id: u32,
    student_name: String,
    grade: String,
    status: String,
}

fn describe(case: &StudentCase) -> String {
    format!(
        "#{} {} ({}) - {}",
        case.id, case.student_name, case.grade, case.status
    )
}

fn find_case(cases: &[StudentCase], id: u32) -> Option<&StudentCase> {
    cases.iter().find(|c| c.id == id)
}

fn search(cases: &[StudentCase], keyword: &str) -> Vec<StudentCase> {
    cases
        .iter()
        .filter(|c| c.student_name.contains(keyword))
        .cloned()
        .collect()
}

fn add_case(cases: &mut Vec<StudentCase>, name: &str, grade: &str) -> Result<(), String> {
    if name.trim().is_empty() || grade.trim().is_empty() {
        return Err(String::from("ชื่อและระดับชั้นต้องไม่ว่าง"));
    }

    let new_id = cases.iter().map(|c| c.id).max().unwrap_or(0) + 1;
    cases.push(StudentCase {
        id: new_id,
        student_name: name.trim().to_string(),
        grade: grade.trim().to_string(),
        status: String::from("รอตรวจ"),
    });
    Ok(())
}

fn remove_case(cases: &mut Vec<StudentCase>, id: u32) -> Result<StudentCase, String> {
    match cases.iter().position(|c| c.id == id) {
        Some(index) => Ok(cases.remove(index)),
        None => Err(format!("ไม่พบเคส {id}")),
    }
}

fn main() {
    let mut cases = vec![
        StudentCase {
            id: 1,
            student_name: String::from("สมชาย ใจดี"),
            grade: String::from("ม.1"),
            status: String::from("รอตรวจ"),
        },
        StudentCase {
            id: 2,
            student_name: String::from("สมหญิง รักเรียน"),
            grade: String::from("ป.5"),
            status: String::from("ส่งกลับ"),
        },
        StudentCase {
            id: 3,
            student_name: String::from("วิชัย มานะ"),
            grade: String::from("ม.3"),
            status: String::from("รับรองแล้ว"),
        },
    ];

    match find_case(&cases, 2) {
        Some(c) => println!("พบ: {}", describe(c)),
        None => println!("ไม่พบเคส"),
    }
    match find_case(&cases, 99) {
        Some(c) => println!("พบ: {}", describe(c)),
        None => println!("ไม่พบเคส 99"),
    }

    for c in search(&cases, "สม") {
        println!("ค้นเจอ: {}", describe(&c));
    }

    match add_case(&mut cases, "มานี มีตา", "ป.6") {
        Ok(()) => println!("เพิ่มเคสสำเร็จ"),
        Err(msg) => println!("ผิดพลาด: {msg}"),
    }
    match add_case(&mut cases, "", "ป.6") {
        Ok(()) => println!("เพิ่มเคสสำเร็จ"),
        Err(msg) => println!("ผิดพลาด: {msg}"),
    }

    match remove_case(&mut cases, 1) {
        Ok(removed) => println!("ลบแล้ว: {}", describe(&removed)),
        Err(msg) => println!("ผิดพลาด: {msg}"),
    }
    match remove_case(&mut cases, 99) {
        Ok(removed) => println!("ลบแล้ว: {}", describe(&removed)),
        Err(msg) => println!("ผิดพลาด: {msg}"),
    }

    println!("ทั้งหมด {} เคส", cases.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<StudentCase> {
        vec![StudentCase {
            id: 1,
            student_name: String::from("สมชาย"),
            grade: String::from("ม.1"),
            status: String::from("รอตรวจ"),
        }]
    }

    #[test]
    fn find_case_returns_none_when_missing() {
        let cases = sample();
        assert!(find_case(&cases, 99).is_none());
    }

    #[test]
    fn add_case_rejects_empty_name() {
        let mut cases = sample();
        assert!(add_case(&mut cases, "", "ป.6").is_err());
        assert_eq!(cases.len(), 1);
    }

    #[test]
    fn remove_case_removes_existing() {
        let mut cases = sample();
        assert!(remove_case(&mut cases, 1).is_ok());
        assert!(cases.is_empty());
    }
}
