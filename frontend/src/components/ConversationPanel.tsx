import { Send, Sparkles } from "lucide-react";
import { useState } from "react";
import { useConversation } from "../queries/useConversation";

export default function ConversationPanel() {
  const [text, setText] = useState("");
  const conversation = useConversation();
  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] planner-panel [padding:16px] [&_.panel-head>svg]:[width:18px] [&_.panel-head>svg]:[color:var(--accent)] conversation-panel [&_form]:[display:flex] [&_form]:[gap:7px] [&_form]:[margin:12px_0] [&_form_input]:[min-width:0] [&_form_input]:[padding:10px_11px] [&_form_input]:[border:1px_solid_var(--separator)] [&_form_input]:[border-radius:var(--control-radius)] [&_form_input]:[color:var(--text)] [&_form_input]:[background:var(--surface-muted)] [&_form_input]:[flex:1] [&_button]:[display:flex] [&_button]:[align-items:center] [&_button]:[justify-content:center] [&_button]:[gap:5px] [&_button_svg]:[width:14px] [&>small]:[display:block] [&>small]:[margin-top:10px] [&>small]:[color:var(--text-muted)] [&>small]:[line-height:1.5]">
      <div className="panel-head"><div><h2>Ask Haven</h2><p>Use the language of your home.</p></div><Sparkles /></div>
      <form onSubmit={(event) => {
        event.preventDefault();
        const request = text.trim();
        if (request) conversation.mutate(request, { onSuccess: () => setText("") });
      }}>
        <input aria-label="Ask Haven" placeholder="What is the Lounge temperature?" value={text} onChange={(event) => setText(event.target.value)} />
        <button aria-label="Send message" className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600]" type="submit" disabled={!text.trim() || conversation.isPending}><Send /></button>
      </form>
      {conversation.data && <div className="assistant-response [padding:12px] [border-radius:var(--control-radius)] [background:var(--accent-soft)] [color:var(--text)] [font-size:12px]" role="status">{conversation.data.speech}</div>}
      {conversation.isError && <div className="quiet-error">Haven couldn't process that request.</div>}
      <small>Try “activate Movie Night”, “turn off Floor Lamp”, or “remember to buy filters”.</small>
    </section>
  );
}
