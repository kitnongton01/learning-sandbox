from fastapi import FastAPI, HTTPException

app = FastAPI()

# ข้อมูลเก็บใน list ในหน่วยความจำ — ปิดเซิร์ฟเวอร์แล้วหาย (ยังไม่มีฐานข้อมูล)
cases = [
    {"id": 1, "student_name": "สมชาย ใจดี", "grade": "ม.1", "status": "รอตรวจ"},
    {"id": 2, "student_name": "สมหญิง รักเรียน", "grade": "ป.5", "status": "ส่งกลับ"},
    {"id": 3, "student_name": "วิชัย มานะ", "grade": "ม.3", "status": "รับรองแล้ว"},
]


@app.get("/health")
def health():
    return {"status": "ok"}


@app.get("/cases")
def list_cases():
    return cases


@app.get("/cases/{case_id}")
def get_case(case_id: int):
    for item in cases:
        if item["id"] == case_id:
            return item
    raise HTTPException(status_code=404, detail="ไม่พบเคสนี้")