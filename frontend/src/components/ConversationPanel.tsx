import { Send, Sparkles } from "lucide-react";
import { useState } from "react";
import { useConversation } from "../queries/useConversation";

export default function ConversationPanel() {
  const [text, setText] = useState("");
  const conversation = useConversation();
  return (
    <section className="panel planner-panel conversation-panel">
      <div className="panel-head"><div><h2>Ask Haven</h2><p>Use the language of your home.</p></div><Sparkles /></div>
      <form onSubmit={(event) => {
        event.preventDefault();
        const request = text.trim();
        if (request) conversation.mutate(request, { onSuccess: () => setText("") });
      }}>
        <input aria-label="Ask Haven" placeholder="What is the Lounge temperature?" value={text} onChange={(event) => setText(event.target.value)} />
        <button aria-label="Send message" className="primary" type="submit" disabled={!text.trim() || conversation.isPending}><Send /></button>
      </form>
      {conversation.data && <div className="assistant-response" role="status">{conversation.data.speech}</div>}
      {conversation.isError && <div className="quiet-error">Haven couldn't process that request.</div>}
      <small>Try “activate Movie Night”, “turn off Floor Lamp”, or “remember to buy filters”.</small>
    </section>
  );
}
