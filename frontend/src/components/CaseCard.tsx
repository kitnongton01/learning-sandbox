import type { StudentCase } from '../types/case'

type CaseCardProps = {
  studentCase: StudentCase
}

export function CaseCard({ studentCase }: CaseCardProps) {
  return (
    <li className="case-card">
      <strong>{studentCase.student_name}</strong>
      <span>{studentCase.grade}</span>
      <span className="case-status">{studentCase.status}</span>
    </li>
  )
}