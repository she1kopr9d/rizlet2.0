export const tableRows = [
  { id: 'd1', title: 'Тихий английский', pair: 'EN → RU', senses: 26, status: 'Опубликован', updated: '11 дек.' },
  { id: 'd2', title: 'Японский N5: числительные', pair: 'JA → RU', senses: 18, status: 'Опубликован', updated: '10 дек.' },
  { id: 'd3', title: 'Немецкий: Der/Die/Das', pair: 'DE → RU', senses: 14, status: 'Черновик', updated: '9 дек.' },
  { id: 'd4', title: 'Phrasal Verbs, разложенные', pair: 'EN → RU', senses: 11, status: 'Приватный', updated: '8 дек.' },
  { id: 'd5', title: 'Идиомы, которые я путаю', pair: 'EN → RU', senses: 4, status: 'Черновик', updated: '7 дек.' },
]

export const barData = [
  { label: '13', count: 17, highlight: true },
  { label: '14', count: 7 },
  { label: '15', count: 10 },
  { label: '16', count: 4 },
  { label: '17', count: 12 },
  { label: '18', count: 8 },
  { label: '19', count: 3 },
  { label: '20', count: 8 },
  { label: '21', count: 5 },
  { label: '22', count: 12 },
]

export const sparkData = [4, 6, 5, 8, 7, 9, 8, 11, 10, 12, 11, 14, 13, 16]

export const codeSamples = {
  import: `import {
  Button, Field, Input, ListGroup, ListRow, Badge
} from './components/ui'`,
  button: `<Button variant="primary" iconRight={<ArrowRight size={16} />}>
  Начать урок
</Button>

<Button variant="secondary">Отмена</Button>`,
  list: `<ListGroup header="Словари">
  <ListRow
    title="Тихий английский"
    subtitle="EN → RU · 26 смыслов"
    leading={<Cover />}
    chevron
    inset
    onClick={open}
  />
</ListGroup>`,
}
