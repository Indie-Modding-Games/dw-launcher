// The few routes of GitHub's issues API the Worker uses, in memory.
export function pretendGithub() {
  const issues = [];
  const json = (data, status = 200) => new Response(JSON.stringify(data), { status, headers: { "Content-Type": "application/json" } });
  const handler = async (input, init = {}) => {
    const url = new URL(String(input));
    const method = init.method ?? "GET";
    const path = url.pathname.replace(/^\/repos\/[^/]+\/[^/]+/, "");
    const body = init.body ? JSON.parse(init.body) : null;
    if (body?.body?.length > 65536) return json({ message: "body is too long" }, 422);
    if (path === "/issues" && method === "GET") {
      const label = url.searchParams.get("labels");
      return json(issues.filter((issue) => issue.labels.includes(label)).slice(0, 1));
    }
    if (path === "/issues" && method === "POST") {
      const issue = { number: issues.length + 1, state: "open", comments: [], ...body };
      issues.push(issue);
      return json(issue, 201);
    }
    const [, number, comments] = /^\/issues\/(\d+)(\/comments)?$/.exec(path) ?? [];
    const issue = issues[number - 1];
    if (!issue) return json({ message: "Not Found" }, 404);
    if (comments) issue.comments.push(body.body);
    else Object.assign(issue, body);
    return json(issue);
  };
  return { issues, handler };
}
