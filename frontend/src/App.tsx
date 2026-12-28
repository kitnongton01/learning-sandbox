import { useEffect, useState } from 'react'
import { getCases } from './services/caseService'
import type { StudentCase } from './types/case'

function App() {
  const [cases, setCases] = useState<StudentCase[]>([])

  useEffect(() => {
    getCases().then(setCases)
  }, [])

  return (
    <main>
      <h1>รายการเคสนักเรียน</h1>
      <ul>
        {cases.map((c) => (
          <li key={c.id}>
            {c.student_name} ({c.grade}) - {c.status}
          </li>
        ))}
      </ul>
    </main>
  )
}

export default App
