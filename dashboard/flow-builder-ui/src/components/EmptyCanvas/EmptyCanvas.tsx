/**
 * dashboard/flow-builder-ui/src/components/EmptyCanvas/EmptyCanvas.tsx
 *
 * Empty canvas module.
 */

import styles from './EmptyCanvas.module.scss';

/** EmptyCanvas - React component. */
export function EmptyCanvas() {
  return (
    <div className={styles.canvas}>
      <span className={styles.coords}>(0, 0, 0)</span>
    </div>
  );
}
