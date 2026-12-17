export interface NexusLookup {
  url: string;
  modId: string | null;
  source: "saved" | "filename" | "search";
  label: string;
}

/**
 * Extracts a numeric Nexus Mod ID from either a raw ID ("107", "#107")
 * or a pasted Nexus Mods URL ("https://www.nexusmods.com/cyberpunk2077/mods/107?tab=files").
 */
export function parseNexusIdInput(input: string): string | null {
  const trimmed = input.trim();
  if (!trimmed) return null;

  const directDigits = trimmed.match(/^#?(\d{1,7})$/);
  if (directDigits) {
    return directDigits[1];
  }

  const urlMatch = trimmed.match(/nexusmods\.com\/[^/]+\/mods\/(\d{1,7})/i);
  if (urlMatch) {
    return urlMatch[1];
  }

  return null;
}

/**
 * Builds a Nexus Mods URL for a Cyberpunk 2077 mod.
 * Priority:
 * 1. Saved Nexus Mod ID from nexus_map.json
 * 2. Auto-detected Nexus Mod ID from the archive filename
 * 3. Cyberpunk 2077 keyword search on Nexus Mods
 */
export function getNexusUrlForMod(
  modName: string,
  savedNexusId?: string | null
): NexusLookup {
  const cleanedSaved = savedNexusId?.trim();
  if (cleanedSaved) {
    return {
      url: `https://www.nexusmods.com/cyberpunk2077/mods/${cleanedSaved}`,
      modId: cleanedSaved,
      source: "saved",
      label: `Open on Nexus (#${cleanedSaved}) ↗`,
    };
  }

  const trimmed = modName.trim();

  // Format 1: "<Name> <ModId> <Version> <YYYY-MM-DDTHH-MMZ> [Hash]"
  const isoMatch = trimmed.match(
    /\s(\d{1,7})\s+\S+\s+\d{4}-\d{2}-\d{2}T\d{2}-\d{2}Z(?:\s+\S+)?$/
  );
  if (isoMatch) {
    const id = isoMatch[1];
    return {
      url: `https://www.nexusmods.com/cyberpunk2077/mods/${id}`,
      modId: id,
      source: "filename",
      label: `Open on Nexus (#${id}) ↗`,
    };
  }

  // Format 2: "<Name>-<ModId>-<Version>-<UnixTimestamp>"
  const dashMatch = trimmed.match(/-(\d{1,7})-[\w.+-]+-\d{9,11}$/);
  if (dashMatch) {
    const id = dashMatch[1];
    return {
      url: `https://www.nexusmods.com/cyberpunk2077/mods/${id}`,
      modId: id,
      source: "filename",
      label: `Open on Nexus (#${id}) ↗`,
    };
  }

  return {
    url: `https://www.nexusmods.com/games/cyberpunk2077/search?keyword=${encodeURIComponent(trimmed)}`,
    modId: null,
    source: "search",
    label: "Search on Nexus ↗",
  };
}
