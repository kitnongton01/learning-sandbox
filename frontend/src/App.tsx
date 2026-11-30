import { CaseCard } from './components/CaseCard'
import { MOCK_CASES } from './mock/cases.mock'

function App() {
  return (
    <main>
      <h1>รายการเคสนักเรียน</h1>
      <ul>
        {MOCK_CASES.map((item) => (
          <CaseCard key={item.id} studentCase={item} />
        ))}
      </ul>
    </main>
  )
}

export default App