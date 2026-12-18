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

fn main() {
    let cases = vec![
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

    println!("ทั้งหมด {} เคส", cases.len());
}
