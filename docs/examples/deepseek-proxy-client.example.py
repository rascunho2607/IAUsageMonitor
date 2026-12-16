"""Exemplo de uso da API DeepSeek através do proxy local do AI Usage Monitor.

Pré-requisitos:
    pip install openai
    $env:DEEPSEEK_API_KEY = "sk-sua-chave-aqui"

Certifique-se de que o AI Usage Monitor está aberto (ou na bandeja) com o
"Proxy local de captura" ativado em http://127.0.0.1:43118.
"""

import os
from openai import OpenAI

client = OpenAI(
    api_key=os.environ["DEEPSEEK_API_KEY"],
    base_url="http://127.0.0.1:43118",
)

# Exemplo 1: Chamada padrão (não-streaming)
response = client.chat.completions.create(
    model="deepseek-chat",
    messages=[{"role": "user", "content": "Responda apenas: ok"}],
)
print("Resposta:", response.choices[0].message.content)

# Exemplo 2: Chamada com streaming SSE (inclua include_usage para captura exata)
stream = client.chat.completions.create(
    model="deepseek-chat",
    messages=[{"role": "user", "content": "Conte de 1 a 3."}],
    stream=True,
    stream_options={"include_usage": True},
)
for chunk in stream:
    if chunk.choices and chunk.choices[0].delta.content:
        print(chunk.choices[0].delta.content, end="", flush=True)
print()
