export function field(form: FormData, name: string) {
    return String(form.get(name) ?? '').trim()
}
