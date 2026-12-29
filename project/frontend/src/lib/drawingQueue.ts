// The bridge assigns revisions on arrival. A later undo/clear must wait for
// earlier strokes, and no queued request may pick up the next room's token.
export class DrawingQueue {
  private tail = Promise.resolve();
  private pending = 0;
  private closed = false;
  private failed = false;
  private readonly onFailure: () => void;

  constructor(onFailure: () => void) {
    this.onFailure = onFailure;
  }

  get hasPending() { return this.pending > 0; }

  submit(write: () => Promise<unknown>): Promise<boolean> {
    if (this.closed) return Promise.resolve(false);
    this.pending++;
    const result = this.tail.then(async () => {
      if (this.closed) return false;
      try {
        return Boolean(await write()) && !this.closed;
      } catch {
        return false;
      }
    });
    this.tail = result.then(ok => {
      this.pending--;
      if (!ok) this.failed = true;
      // Let subsequent edits finish before fetching the authoritative drawing.
      if (!this.closed && !this.pending && this.failed) this.onFailure();
    });
    return result;
  }

  async flush(): Promise<boolean> {
    await this.tail;
    return !this.closed && !this.failed && !this.hasPending;
  }

  close() { this.closed = true; }
}
