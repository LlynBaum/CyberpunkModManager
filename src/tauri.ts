import { invoke, InvokeArgs } from "@tauri-apps/api/core";

export async function invokeCommand<T>(
  command: string,
  args?: InvokeArgs
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (err) {
    console.error(`[Tauri Command Failed] "${command}"`, {
      command,
      args: args ?? {},
      error: err,
    });
    throw new Error(`[${command}] ${String(err)}`);
  }
}
