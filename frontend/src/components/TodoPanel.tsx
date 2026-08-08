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
    <section className="panel planner-panel">
      <div className="panel-head"><div><h2>To-do</h2><p>Local household reminders.</p></div></div>
      <form className="planner-create" onSubmit={(event) => {
        event.preventDefault();
        if (!title.trim()) return;
        createTodo.mutate({ title: title.trim(), completed: false, due: null }, { onSuccess: () => setTitle("") });
      }}>
        <input aria-label="New to-do" placeholder="Add a task" value={title} onChange={(event) => setTitle(event.target.value)} />
        <button className="secondary" type="submit" disabled={!title.trim() || createTodo.isPending}><Plus />Add</button>
      </form>
      <div className="todo-list">
        {!isPending && todos.length === 0 && <p className="planner-empty">Nothing needs your attention.</p>}
        {todos.map((todo) => (
          <div className={todo.completed ? "todo-row complete" : "todo-row"} key={todo.id}>
            <input
              aria-label={`Complete ${todo.title}`}
              type="checkbox"
              checked={todo.completed}
              onChange={() => updateTodo.mutate({ id: todo.id, input: { title: todo.title, completed: !todo.completed, due: todo.due } })}
            />
            <span>{todo.title}</span>
            <button className="icon-action" aria-label={`Delete ${todo.title}`} onClick={() => deleteTodo.mutate(todo.id)}><Trash2 /></button>
          </div>
        ))}
      </div>
    </section>
  );
}
