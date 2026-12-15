/** Trail mark: a path that bends and ends in a node. */
export function Mark({ size = 22 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" aria-hidden="true">
      <path d="M4 19c7 0 3-14 10-14h3" />
      <circle cx="19" cy="5" r="2" fill="currentColor" stroke="none" />
    </svg>
  );
}
