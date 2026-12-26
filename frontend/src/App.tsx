import { useState } from 'react'
import { CaseCard } from './components/CaseCard'
import { MOCK_CASES } from './mock/cases.mock'
import type { StudentCase } from './types/case'

function App() {
  const [cases, setCases] = useState<StudentCase[]>(MOCK_CASES)
  const [search, setSearch] = useState('')
  const [newName, setNewName] = useState('')
  const [newGrade, setNewGrade] = useState('')

  const visibleCases = cases.filter((item) => item.student_name.includes(search))

  function handleAddCase(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (newName.trim() === '' || newGrade.trim() === '') return

    const newCase: StudentCase = {
      id: Date.now(),
      student_name: newName.trim(),
      grade: newGrade.trim(),
      status: 'รอตรวจ',
    }
    setCases([...cases, newCase])
    setNewName('')
    setNewGrade('')
  }

  return (
    <main>
      <h1>รายการเคสนักเรียน</h1>

      <form onSubmit={handleAddCase}>
        <label htmlFor="new-name">ชื่อนักเรียน</label>
        <input id="new-name" value={newName} onChange={(e) => setNewName(e.target.value)} />

        <label htmlFor="new-grade">ระดับชั้น</label>
        <input id="new-grade" value={newGrade} onChange={(e) => setNewGrade(e.target.value)} />

        <button type="submit">เพิ่มเคส</button>
      </form>

      <label htmlFor="search">ค้นหาชื่อนักเรียน</label>
      <input id="search" value={search} onChange={(e) => setSearch(e.target.value)} />

      {visibleCases.length === 0 ? (
        <p>ไม่พบเคสที่ค้นหา</p>
      ) : (
        <ul>
          {visibleCases.map((item) => (
            <CaseCard key={item.id} studentCase={item} />
          ))}
        </ul>
      )}
    </main>
  )
}

export default App