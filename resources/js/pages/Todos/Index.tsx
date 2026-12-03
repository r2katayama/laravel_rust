import { Form, router } from '@inertiajs/react';

interface Todo {
    id: number;
    title: string;
    completed_at: string | null;
}

interface Props {
    todos: Todo[];
    titleMaxLength: number;
}

export default function Index({ todos, titleMaxLength }: Props) {
    const remaining = todos.filter((todo) => todo.completed_at === null).length;

    return (
        <div className="min-h-screen bg-[#fdfdfc] px-4 py-12 text-[#1b1b18] sm:py-20">
            <main className="mx-auto flex w-full max-w-xl flex-col gap-6">
                <header className="flex items-baseline justify-between gap-4">
                    <h1 className="text-2xl font-semibold tracking-tight">ToDo</h1>
                    <p className="text-sm text-[#706f6c]">
                        {todos.length === 0 ? 'まだ何もありません' : `残り ${remaining} 件 / 全 ${todos.length} 件`}
                    </p>
                </header>

                <Form
                    action="/todos"
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="flex flex-col gap-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="flex gap-2">
                                <input
                                    type="text"
                                    name="title"
                                    maxLength={titleMaxLength}
                                    placeholder="やることを入力"
                                    aria-label="タイトル"
                                    aria-invalid={errors.title ? true : undefined}
                                    aria-describedby={errors.title ? 'title-error' : undefined}
                                    autoFocus
                                    className="min-w-0 grow rounded-md border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm outline-none placeholder:text-[#a1a09a] focus:border-[#1b1b18]/40 focus:ring-2 focus:ring-[#1b1b18]/10 aria-invalid:border-[#F53003]"
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="shrink-0 rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white transition hover:bg-black focus-visible:ring-2 focus-visible:ring-[#1b1b18]/40 focus-visible:outline-none disabled:opacity-50"
                                >
                                    追加
                                </button>
                            </div>
                            {errors.title && (
                                <p id="title-error" role="alert" className="text-sm text-[#F53003]">
                                    {errors.title}
                                </p>
                            )}
                        </>
                    )}
                </Form>

                {todos.length > 0 && (
                    <ul className="divide-y divide-[#1b1b18]/10 overflow-hidden rounded-lg border border-[#1b1b18]/10 bg-white">
                        {todos.map((todo) => (
                            <TodoItem key={todo.id} todo={todo} />
                        ))}
                    </ul>
                )}
            </main>
        </div>
    );
}

function TodoItem({ todo }: { todo: Todo }) {
    const completed = todo.completed_at !== null;
    const completion = `/todos/${todo.id}/completion`;

    function toggle() {
        if (completed) {
            router.delete(completion, { preserveScroll: true });
        } else {
            router.post(completion, {}, { preserveScroll: true });
        }
    }

    return (
        <li className="group flex items-center gap-3 px-4 py-3">
            <input
                id={`todo-${todo.id}`}
                type="checkbox"
                checked={completed}
                onChange={toggle}
                className="size-4 shrink-0 cursor-pointer accent-[#1b1b18]"
            />
            <label
                htmlFor={`todo-${todo.id}`}
                className={`min-w-0 grow cursor-pointer text-sm wrap-anywhere ${completed ? 'text-[#a1a09a] line-through' : ''}`}
            >
                {todo.title}
            </label>
            <button
                type="button"
                onClick={() => router.delete(`/todos/${todo.id}`, { preserveScroll: true })}
                aria-label={`「${todo.title}」を削除`}
                className="shrink-0 rounded-md px-2 py-1 text-xs text-[#706f6c] transition hover:bg-[#F53003]/10 hover:text-[#F53003] focus-visible:ring-2 focus-visible:ring-[#F53003]/40 focus-visible:outline-none"
            >
                削除
            </button>
        </li>
    );
}
