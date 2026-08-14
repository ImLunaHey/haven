import { Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import { useCreateTodo } from "../queries/useCreateTodo";
import { useDeleteTodo } from "../queries/useDeleteTodo";
import { useTodosQuery } from "../queries/useTodosQuery";
import { useUpdateTodo } from "../queries/useUpdateTodo";

export default function TodoPanel() {
  const [title, setTitle] = useState("");
  const { data: todos = [], isPending } = useTodosQuery();
  const createTodo = useCreateTodo();
  const updateTodo = useUpdateTodo();
  const deleteTodo = useDeleteTodo();
  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] planner-panel [padding:16px] [&_.panel-head>svg]:[width:18px] [&_.panel-head>svg]:[color:var(--accent)]">
      <div className="panel-head"><div><h2>To-do</h2><p>Local household reminders.</p></div></div>
      <form className="planner-create [display:flex] [gap:7px] [margin:12px_0] [&_input]:[min-width:0] [&_input]:[padding:10px_11px] [&_input]:[border:1px_solid_var(--separator)] [&_input]:[border-radius:var(--control-radius)] [&_input]:[color:var(--text)] [&_input]:[background:var(--surface-muted)] [&_input]:[flex:1] [&_button]:[display:flex] [&_button]:[align-items:center] [&_button]:[justify-content:center] [&_button]:[gap:5px] [&_button_svg]:[width:14px]" onSubmit={(event) => {
        event.preventDefault();
        if (!title.trim()) return;
        createTodo.mutate({ title: title.trim(), completed: false, due: null }, { onSuccess: () => setTitle("") });
      }}>
        <input aria-label="New to-do" placeholder="Add a task" value={title} onChange={(event) => setTitle(event.target.value)} />
        <button className="secondary" type="submit" disabled={!title.trim() || createTodo.isPending}><Plus />Add</button>
      </form>
      <div className="todo-list [display:grid]">
        {!isPending && todos.length === 0 && <p className="planner-empty [color:var(--text-muted)] [font-size:11px]">Nothing needs your attention.</p>}
        {todos.map((todo) => (
          <div className={todo.completed ? "todo-row [&_svg]:[width:14px] [display:grid] [align-items:center] [gap:9px] [min-height:44px] [border-bottom:1px_solid_var(--separator)] [grid-template-columns:18px_minmax(0,1fr)_30px] [&.complete_span]:[color:var(--text-muted)] [&.complete_span]:[text-decoration:line-through] complete" : "todo-row [&_svg]:[width:14px] [display:grid] [align-items:center] [gap:9px] [min-height:44px] [border-bottom:1px_solid_var(--separator)] [grid-template-columns:18px_minmax(0,1fr)_30px] [&.complete_span]:[color:var(--text-muted)] [&.complete_span]:[text-decoration:line-through]"} key={todo.id}>
            <input
              aria-label={`Complete ${todo.title}`}
              type="checkbox"
              checked={todo.completed}
              onChange={() => updateTodo.mutate({ id: todo.id, input: { title: todo.title, completed: !todo.completed, due: todo.due } })}
            />
            <span>{todo.title}</span>
            <button className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]" aria-label={`Delete ${todo.title}`} onClick={() => deleteTodo.mutate(todo.id)}><Trash2 /></button>
          </div>
        ))}
      </div>
    </section>
  );
}
