
import { useState } from 'react'
import { CaseCard } from './components/CaseCard'
import { MOCK_CASES } from './mock/cases.mock'

function App() {
  const [search, setSearch] = useState('')

  const visibleCases = MOCK_CASES.filter((item) =>
    item.student_name.includes(search),
  )

  return (
    <main>
      <h1>รายการเคสนักเรียน</h1>

      <label htmlFor="search">ค้นหาชื่อนักเรียน</label>
      <input
        id="search"
        value={search}
        onChange={(event) => setSearch(event.target.value)}
      />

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