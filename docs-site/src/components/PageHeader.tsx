interface PageHeaderProps {
  eyebrow: string;
  title: string;
  description: string;
}

export const PageHeader = ({ eyebrow, title, description }: PageHeaderProps) => (
  <header className="max-w-3xl">
    <p className="text-xs font-semibold uppercase tracking-[0.16em] text-accent">{eyebrow}</p>
    <h1 className="mt-3 text-balance text-3xl font-semibold tracking-[-0.035em] text-strong sm:text-4xl lg:text-5xl">
      {title}
    </h1>
    <p className="mt-4 text-pretty text-base leading-7 text-muted sm:text-lg sm:leading-8">{description}</p>
  </header>
);
