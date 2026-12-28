//! Topic hints for technical questions (2026-12-23).
//! Measured: on technical and design questions the bot gave the first plausible idea and skipped
//! checks a strong answer contains (data dependencies between steps, numbers, failures, cost).
//! A keyword match adds 1-2 short lines saying what a complete answer on this topic includes.
//! It costs a few hundred bytes per question, not a bigger system prompt.

/// (keywords in lowercase, hint text). Keywords are English and Russian (speech may be either).
const TOPICS: &[(&[&str], &str)] = &[
    (&["latency", "slow", "faster", "speed up", "first word", "time budget", "задержк", "медленн", "быстрее", "ускор"],
     "Speed: add up step times first. Check what each step needs as input before saying steps can run in parallel (search needs the transcript, the model needs the chunks chosen by the reranker). Safe cuts: stream, cache, smaller model, shorter step, run a pure check after the answer is shown. Measure p95 (the slow 5% of requests), not the average."),
    (&["access", "permission", "another customer", "other customer", "allowed to see", "rbac", "tenant", "права", "доступ", "чужие документ"],
     "Access control: enforce it in code before the text reaches the model. The role comes from the server login, never from the message text. The filter sits inside the search query. A prompt rule alone can be tricked. Log denied tries and test with attack prompts."),
    (&["prompt injection", "jailbreak", "injection", "инъекц", "джейлбрейк"],
     "Injection: you cannot stop it fully, so limit damage. Keep instructions apart from retrieved text, treat documents as data, give tools minimum rights, check output against a schema, filter input, and check access in code."),
    (&["hallucinat", "галлюцин", "make things up", "выдумыва"],
     "Hallucinations: give trusted sources, answer only from them, allow 'I don't know', show the source, check the answer against it, and measure with a test set."),
    (&["chunk", "чанк", "split document", "разбив"],
     "Chunking: depends on document type and question type; small finds exact facts but loses context, big adds noise and cost. Cut at headings, add overlap, keep titles with each piece, and pick the size by measuring recall on real questions."),
    (&["rerank", "ранжир"],
     "Reranker: a second model reads the question and each text together, so it judges better than vector search; it is slower, so run it only on the top 20-50 candidates. Measure the gain (Recall@k, nDCG) against the added time."),
    (&["hybrid", "bm25", "keyword search", "гибридн"],
     "Hybrid search: keyword search for exact words, codes and names plus meaning search for same idea in other words, merged (for example by RRF, rank fusion), then a reranker."),
    (&["evaluat", " eval ", "evals", "test set", "golden", "benchmark", "метрик", "оценк", "оценива"],
     "Evaluation: build a test set from real questions with known good answers; score search and answer separately (recall of the right chunk, faithfulness to the text); use a model judge but check it against human labels; failures from production go back into the set; run it before every release."),
    (&["monitor", "observab", "trace", "langfuse", "мониторинг", "трейс"],
     "Monitoring: log request, retrieved chunks, prompt, answer, cost and latency per step; track quality with a sample review and user feedback; alert on drops; keep traces to replay failures."),
    (&["failure", "failover", "outage", "provider down", "rate limit", "429", "retry", "fallback", "сбой", "отказ", "лимит"],
     "Failures: retry with growing pauses and respect Retry-After, a queue, a backup model or provider, a circuit breaker, a safe refusal or hand-off to a person; never retry endlessly."),
    (&["cost", "price", "expensive", "budget", "token usage", "стоимост", "дорог", "бюджет", "цена"],
     "Cost: measure tokens per step first. Cheapest first: shorter prompts, cache (exact and meaning-based), prompt caching, route easy questions to a small model, batch; check the quality drop on the test set."),
    (&["cache", "caching", "кэш"],
     "Caching: exact cache by prompt, model and settings; meaning cache only on very close matches; put user permissions and prompt version into the key; expiry; skip personal or fast-changing answers."),
    (&["agent", "tool call", "loop", "langgraph", "агент", "цикл"],
     "Agents: use an agent only when steps cannot be fixed in advance. Set a step limit, stop repeated identical calls, make tool errors clear, keep tools few and minimal in rights, trace every step, and send risky actions to a human."),
    (&["structured output", "json", "pydantic", "schema", "схем"],
     "Structured output: strict schema (Pydantic), validate every answer, retry with the error message, then send to a person; measure the share of broken outputs."),
    (&["pii", "personal data", "masking", "persistent data", "персональн", "маскир"],
     "Personal data: mask at one entry point before the model, restore after, keep only masked text in logs, limit who can read traces."),
    (&["roll out", "rollout", "a/b", "ab test", "canary", "new prompt version", "new model", "experiment", "эксперимент"],
     "Rollout: run the fixed test set first, then a small share of traffic, watch quality, cost and speed against the old version, ramp up in steps, keep a quick way back. Agree the main metric and guardrails before the experiment, and run it long enough to cover weekdays and weekends."),
    (&["fine-tun", "fine tun", "дообуч", "lora"],
     "Fine-tuning vs alternatives: try prompt and RAG first; fine-tune for style, format or a narrow task with thousands of clean examples and when cost or latency matter; compare on the same test set."),
    (&["context window", "long document", "long context", "lost in the middle", "контекстн", "длинн"],
     "Long context: send only useful pieces (retrieval), summarize in layers, keep titles with pieces, put key facts first or last because models lose the middle, use a bigger window only if the task needs the full text."),
    (&["memory", "forget", "conversation history", "память", "забыва"],
     "Chat memory: look at the exact prompt first; keep user constraints in a separate memory block in every prompt, a rolling summary that must keep rules, search old messages by meaning, and test with long chats."),
    (&["pipeline", "ingestion", "index", "duplicate", "reindex", "stale", "пайплайн", "индекс", "дубл"],
     "Ingestion: measure where files fail, send bad files to an error queue, give each document an id from its content hash so reruns update instead of duplicating, version chunks, drop deleted documents from the index, run in batches and parallel files."),
    (&["vector database", "qdrant", "pgvector", "pinecone", "embedding model", "векторн", "эмбеддинг"],
     "Vector search: choose by scale, filtering needs, and what the team already runs; check recall on your own questions, not only benchmarks; keep metadata filters (department, date, permissions)."),
    (&["design a", "design the", "architecture", "end to end", "спроектир", "архитектур"],
     "Design: agree the goal and numbers first (load, budget, cost of a mistake, quality target) without inventing figures; main flow; how quality is measured; what happens on failure; cost and speed; what breaks first at 10x growth (usually model provider limits and price, then search)."),
    (&["chat bot", "chatbot", "support bot", "assistant", "customer asks", "customers ask", "handles returns", "чат-бот", "чатбот", "бот отвечает", "ассистент"],
     "Bot with outside systems. Answer short, 4-5 lines max, this order: (1) first ask the client for budget and answer speed; (2) the customer comes from the login session in code, never from the model; (3) money or write actions: limit, human approval, idempotency key so a repeat click does nothing twice; (4) one line each only if room: cost and requests per second, cache key includes the customer, provider limit breaks first at 10x."),
    (&["scale", "10x", "ten times", "growth", " load", "traffic", "масштаб", "нагрузк", "рост"],
     "Scaling: find the first bottleneck by measuring (model provider limits and price, then search, then storage); remedies in order: cache, batching, smaller model, queues, then more workers."),
    (&["model choice", "which model", "compare models", "choose a model", "build or buy", "build vs buy", "выбор модел", "купить или"],
     "Choosing: write the quality bar, data rules, speed and cost first; test candidates on the same real examples; compare quality, latency and cost per request; the cheaper model wins if quality is close; data that cannot leave the network decides for self-hosting."),
    (&["classif", "ticket", "категор", "классиф"],
     "Classification with an LLM: start zero-shot, add definitions and few-shot for hard cases, chain-of-thought only if errors need reasoning, fine-tune with enough labels; compare macro F1 and the confusion matrix."),
    (&["churn", "no labeled", "little data", "ml project", "model for", "baseline", "лейбл", "мало данных"],
     "ML scoping: first the decision the score will drive, one agreed label definition, a time-based split, no features from after the event, a simple baseline, then improve; report a number tied to the business action."),
    (&["audit", "compliance", "logging", "аудит"],
     "Audit trail: one record per answer in write-once storage: who asked, question, sources, model and prompt version, answer, trace id; mask personal data first; limit who can read."),
    (&["approved", "only from", "grounded", "citation", "source", "утвержден", "источник"],
     "Grounding: only approved documents in the index, a filter on the approved tag, answer only from the found text or say 'I don't know', a code check that each claim points to a real source, refuse when nothing good is found."),
    (&["debug", "wrong answer", "bug", "not working", "broken", "cause", "почему не", "ошибк"],
     "Debugging: name the most likely cause and what to check first; look at the exact prompt and trace; change one thing at a time; confirm the fix by replaying the failing case and re-running the test set."),
];

/// Up to two topic hints for a technical question, most keyword hits first.
pub fn topic_hints(text: &str) -> Vec<&'static str> {
    let q = text.to_lowercase();
    // Experience and story questions are answered from the candidate's profile, not from theory.
    const PERSONAL: &[&str] = &[
        "have you", "did you", "tell me about", "your experience", "your role", "you worked",
        "ваш опыт", "вы работали", "вы делали", "расскажите о", "у вас был",
    ];
    if PERSONAL.iter().any(|p| q.contains(p)) {
        return Vec::new();
    }
    let mut hits: Vec<(usize, usize)> = TOPICS
        .iter()
        .enumerate()
        .filter_map(|(i, (keys, _))| {
            let n = keys.iter().filter(|k| q.contains(*k)).count();
            (n > 0).then_some((n, i))
        })
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    hits.into_iter().take(2).map(|(_, i)| TOPICS[i].1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_topics() {
        assert!(topic_hints("Which step does not have to finish before we show the answer, to cut latency?")[0].starts_with("Speed"));
        assert!(topic_hints("How do you stop a user from seeing another customer's documents?")[0].starts_with("Access"));
        assert!(topic_hints("Design a chat bot that answers order status and handles returns")[0].starts_with("Bot with"));
        assert!(topic_hints("Tell me about yourself").is_empty());
        assert!(topic_hints("a b c d").len() <= 2);
    }
}
