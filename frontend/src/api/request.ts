export async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(path, {
    ...init,
    headers: { "content-type": "application/json", ...init?.headers },
  });
  if (!response.ok) {
    const detail = await response.text();
    const method = (init?.method ?? "GET").toUpperCase();
    const status = [response.status, response.statusText].filter(Boolean).join(" ");
    const summary = `${method} ${path} failed (${status})`;
    throw new Error(detail ? `${summary}: ${detail}` : summary);
  }
  return response.json() as Promise<T>;
}

export async function requestStatus(
  path: string,
  init?: RequestInit,
): Promise<void> {
  const response = await fetch(path, init);
  if (!response.ok) throw new Error(`Request failed (${response.status})`);
}
