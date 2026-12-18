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

fn main() {
    let case = StudentCase {
        id: 1,
        student_name: String::from("สมชาย ใจดี"),
        grade: String::from("ม.1"),
        status: String::from("รอตรวจ"),
    };

    println!("{}", describe(&case));
    println!("{}", describe(&case));
}
