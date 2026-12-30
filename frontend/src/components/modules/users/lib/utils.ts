import type { z } from "zod";
import type { userSchema } from "./schemas";

export function getUserDisplayName(user: z.infer<typeof userSchema>): string {
    const name = [user.last_name, user.first_name]
        .filter((part): part is string => typeof part === "string" && !!part)
        .join(" ")
        .trim();

    return name || user.email;
}
