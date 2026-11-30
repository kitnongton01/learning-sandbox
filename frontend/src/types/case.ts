
export type CaseStatus = 'รอตรวจ' | 'ส่งกลับ' | 'รับรองแล้ว'

export type StudentCase = {
  id: number
  student_name: string
  grade: string
  status: CaseStatus
}