import type { StudentCase } from '../types/case'

const API_BASE_URL = 'http://localhost:8000'

export async function getCases(): Promise<StudentCase[]> {
    const response = await fetch(`${API_BASE_URL}/cases`)
    if (!response.ok) {
        throw new Error(`โหลดข้อมูลไม่สำเร็จ (${response.status})`)
    }
    return response.json()
}