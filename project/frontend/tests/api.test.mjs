import { test } from 'node:test'
import assert from 'node:assert/strict'
import { HttpClient } from '../src/api/client.ts'
import { collectPages } from '../src/api/contracts.ts'

function mockClient(adapter) {
    const client = new HttpClient('/api/v1')
    client.instance.defaults.adapter = adapter
    return client
}

test('unwraps single resources and empty responses', async () => {
    const client = mockClient(async ({ method }) =>
        method === 'delete'
            ? { status: 204, data: '' }
            : { status: 200, data: { data: { id: 42 } } },
    )
    assert.deepEqual(await client.get('/test'), { id: 42 })
    assert.equal(await client.delete('/test'), undefined)
})

test('passes pagination and loads the entire catalogue in order', async () => {
    const client = mockClient(async ({ params }) => {
        const { page, per_page } = params
        assert.equal(per_page, 100)
        return { status: 200, data: { data: [page], meta: { page, has_next: page < 3 } } }
    })
    const result = await collectPages(
        (params, signal) => client.getPage('/test', params, signal),
        new AbortController().signal,
    )
    assert.deepEqual(result, [1, 2, 3])
})

test('exposes API error messages and preserves field details', async () => {
    const error = {
        code: 'validation_error',
        message: 'Ошибка валидации',
        details: { page: 'Неверная страница' },
    }
    const client = mockClient(async () => {
        throw Object.assign(new Error('422'), { isAxiosError: true, response: { data: { error } } })
    })
    await assert.rejects(
        client.getPage('/test'),
        (err) =>
            err.message === error.message &&
            err.response.data.error.details.page === error.details.page,
    )
})
