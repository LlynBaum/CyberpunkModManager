import { useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { openUrl } from "@tauri-apps/plugin-opener";
import {
  AddToCollectionModal,
  CollectionTarget,
} from "./components/AddToCollectionModal";
import { CollectionsView } from "./components/CollectionsView";
import { ConfirmModal } from "./components/ConfirmModal";
import { ImportModal } from "./components/ImportModal";
import { ModInspector } from "./components/ModInspector";
import { MoveModModal } from "./components/MoveModModal";
import { SettingsModal } from "./components/SettingsModal";
import { TextPromptModal } from "./components/TextPromptModal";
import { UpdateModModal } from "./components/UpdateModModal";
import { getNexusUrlForMod } from "./nexus";
import { invokeCommand } from "./tauri";
import {
  AppConfig,
  Collection,
  Folder,
  formatModFileType,
  LibraryItem,
  Mod,
} from "./types";
import "./App.css";

function formatErr(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

type ActiveTab = "library" | "collections";

type BusyAction =
  | { kind: "install"; modPath: string; modName: string }
  | { kind: "uninstall"; modPath: string; modName: string }
  | { kind: "move"; modPath: string; modName: string }
  | { kind: "update"; modPath: string; modName: string }
  | { kind: "library_op" }
  | { kind: "scan" }
  | { kind: "collection" }
  | { kind: "settings" }
  | { kind: "clear" }
  | { kind: "import" };

type PromptState =
  | { kind: "create_folder" }
  | { kind: "rename_folder"; folder: Folder }
  | { kind: "rename_mod"; mod: Mod };

type ConfirmState =
  | { kind: "delete_folder"; folder: Folder }
  | { kind: "delete_mod"; mod: Mod }
  | {
      kind: "add_folder_to_collection";
      folder: Folder;
      collectionName: string;
      createCollectionFirst: boolean;
    };

function App() {
  const [activeTab, setActiveTab] = useState<ActiveTab>("library");
  const [appConfig, setAppConfig] = useState<AppConfig | null>(null);
  const [isInitializing, setIsInitializing] = useState(true);
  const [showSettings, setShowSettings] = useState(false);
  const [settingsError, setSettingsError] = useState<string | null>(null);
  const [showImport, setShowImport] = useState(false);
  const [modToMove, setModToMove] = useState<Mod | null>(null);
  const [modToUpdate, setModToUpdate] = useState<Mod | null>(null);
  const [droppedUpdatePath, setDroppedUpdatePath] = useState<string | null>(
    null
  );
  const [selectedMod, setSelectedMod] = useState<Mod | null>(null);
  const [selectedModCollections, setSelectedModCollections] = useState<
    string[]
  >([]);
  const [isLoadingModCollections, setIsLoadingModCollections] = useState(false);
  const [jumpToCollection, setJumpToCollection] = useState<string | null>(null);
  const [collectionTarget, setCollectionTarget] =
    useState<CollectionTarget | null>(null);
  const [promptState, setPromptState] = useState<PromptState | null>(null);
  const [confirmState, setConfirmState] = useState<ConfirmState | null>(null);
  const [openMenuPath, setOpenMenuPath] = useState<string | null>(null);
  const [collections, setCollections] = useState<string[]>([]);
  const [draggedMod, setDraggedMod] = useState<Mod | null>(null);
  const [dropTargetPath, setDropTargetPath] = useState<string | null>(null);
  const [isDraggingExternal, setIsDraggingExternal] = useState(false);
  const [folderStack, setFolderStack] = useState<Folder[]>([]);
  const [items, setItems] = useState<LibraryItem[]>([]);
  const [deployedMods, setDeployedMods] = useState<Set<string>>(new Set());
  const [nexusModIds, setNexusModIds] = useState<Record<string, string>>({});
  const [isLoadingFolder, setIsLoadingFolder] = useState(false);
  const [busyAction, setBusyAction] = useState<BusyAction | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);

  const currentFolder = folderStack[folderStack.length - 1];
  const parentFolder =
    folderStack.length > 1 ? folderStack[folderStack.length - 2] : undefined;
  const isBusy = isLoadingFolder || busyAction !== null;

  // Keep latest state accessible inside the native OS drag-and-drop listener
  const appConfigRef = useRef<AppConfig | null>(appConfig);
  appConfigRef.current = appConfig;
  const currentFolderRef = useRef<Folder | undefined>(currentFolder);
  currentFolderRef.current = currentFolder;
  const isBusyRef = useRef(isBusy);
  isBusyRef.current = isBusy;
  const draggedModRef = useRef<Mod | null>(draggedMod);
  draggedModRef.current = draggedMod;
  const activeTabRef = useRef<ActiveTab>(activeTab);
  activeTabRef.current = activeTab;
  const modToUpdateRef = useRef<Mod | null>(modToUpdate);
  modToUpdateRef.current = modToUpdate;

  // Close any open `⋯` row action menu when clicking anywhere outside
  useEffect(() => {
    if (!openMenuPath) return;
    const close = () => setOpenMenuPath(null);
    window.addEventListener("click", close);
    return () => window.removeEventListener("click", close);
  }, [openMenuPath]);

  // Auto-dismiss finished status messages after 4 seconds (never while an operation is still running)
  useEffect(() => {
    if (!status || busyAction !== null) return;
    const timer = window.setTimeout(() => {
      setStatus(null);
    }, 4000);
    return () => window.clearTimeout(timer);
  }, [status, busyAction]);

  async function refreshDeployedMods(config: AppConfig | null = appConfig) {
    if (!config) return;
    const names = await invokeCommand<string[]>("get_deployed_mods", {
      appConfig: config,
    });
    setDeployedMods(new Set(names));
  }

  async function refreshCollections(config: AppConfig | null = appConfig) {
    if (!config) return;
    const names = await invokeCommand<string[]>("list_collections", {
      appConfig: config,
    });
    setCollections(names.sort((a, b) => a.localeCompare(b)));
  }

  async function refreshNexusModIds(
    config: AppConfig | null = appConfig
  ): Promise<Record<string, string>> {
    if (!config) return {};
    const ids = await invokeCommand<Record<string, string>>(
      "get_nexus_mod_ids",
      { appConfig: config }
    );
    setNexusModIds(ids);
    return ids;
  }

  async function refreshSelectedModCollections(
    mod: Mod | null = selectedMod,
    config: AppConfig | null = appConfig
  ) {
    if (!mod || !config) {
      setSelectedModCollections([]);
      return;
    }
    try {
      setIsLoadingModCollections(true);
      const names = await invokeCommand<string[]>(
        "list_all_collection_of_mod",
        {
          appConfig: config,
          modFile: mod,
        }
      );
      setSelectedModCollections(names.sort((a, b) => a.localeCompare(b)));
    } catch (err) {
      setSelectedModCollections([]);
      setError(formatErr(err));
    } finally {
      setIsLoadingModCollections(false);
    }
  }

  useEffect(() => {
    refreshSelectedModCollections(selectedMod, appConfig);
  }, [selectedMod, appConfig]);

  async function reloadCurrentFolder() {
    if (!currentFolder) return;
    const content = await invokeCommand<LibraryItem[]>("get_items", {
      folder: currentFolder,
    });
    setItems(content);
  }

  async function loadLibraryForConfig(config: AppConfig) {
    try {
      setIsLoadingFolder(true);
      setError(null);
      const [root] = await Promise.all([
        invokeCommand<Folder>("get_root_folder", { appConfig: config }),
        refreshDeployedMods(config),
        refreshCollections(config),
        refreshNexusModIds(config),
      ]);
      const content = await invokeCommand<LibraryItem[]>("get_items", {
        folder: root,
      });
      setItems(content);
      setFolderStack([root]);
    } catch (err) {
      setFolderStack([]);
      setItems([]);
      setError(formatErr(err));
    } finally {
      setIsLoadingFolder(false);
    }
  }

  async function handleSaveSettings(nextConfig: AppConfig) {
    try {
      setSettingsError(null);
      setBusyAction({ kind: "settings" });
      await invokeCommand("save_app_config", { appConfig: nextConfig });
      setAppConfig(nextConfig);
      setShowSettings(false);
      setStatus("Settings saved");
      await loadLibraryForConfig(nextConfig);
    } catch (err) {
      setSettingsError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleCreateFolder(newFolderName: string) {
    if (!currentFolder) return;
    try {
      setError(null);
      setBusyAction({ kind: "library_op" });
      await invokeCommand("create_folder", {
        folder: currentFolder,
        newFolder: newFolderName,
      });
      await reloadCurrentFolder();
      setStatus(`Created folder "${newFolderName}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleRenameFolder(folder: Folder, newName: string) {
    try {
      setError(null);
      setBusyAction({ kind: "library_op" });
      await invokeCommand("rename_folder", {
        appConfig,
        folder,
        newName,
      });
      await reloadCurrentFolder();
      setStatus(`Renamed folder "${folder.name}" to "${newName}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleDeleteFolder(folder: Folder) {
    try {
      setError(null);
      setBusyAction({ kind: "library_op" });
      await invokeCommand("delete_folder", {
        appConfig,
        folder,
      });
      await reloadCurrentFolder();
      setStatus(`Deleted folder "${folder.name}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleRenameMod(mod: Mod, newName: string) {
    try {
      setError(null);
      setBusyAction({ kind: "library_op" });
      await invokeCommand("rename_mod_archive", {
        appConfig,
        modFile: mod,
        newName,
      });
      if (selectedMod?.path === mod.path) {
        setSelectedMod(null);
      }
      await Promise.all([
        reloadCurrentFolder(),
        refreshDeployedMods(),
        refreshNexusModIds(),
      ]);
      setStatus(`Renamed "${mod.name}" to "${newName}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleDeleteMod(mod: Mod) {
    try {
      setError(null);
      setBusyAction({ kind: "library_op" });
      await invokeCommand("delete_mod_archive", {
        appConfig,
        modFile: mod,
      });
      if (selectedMod?.path === mod.path) {
        setSelectedMod(null);
      }
      await Promise.all([
        reloadCurrentFolder(),
        refreshDeployedMods(),
        refreshNexusModIds(),
      ]);
      setStatus(`Deleted "${mod.name}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleCreateCollection(collectionName: string) {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({ kind: "collection" });
      await invokeCommand("create_collection", {
        appConfig,
        collectionName,
      });
      await refreshCollections();
      setStatus(`Created collection "${collectionName}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleRenameCollection(
    oldName: string,
    newName: string
  ): Promise<boolean> {
    if (!appConfig) return false;
    try {
      setError(null);
      setBusyAction({ kind: "collection" });
      await invokeCommand("rename_collection", {
        appConfig,
        collectionName: oldName,
        newName,
      });
      await refreshCollections();
      setStatus(`Renamed collection "${oldName}" to "${newName}"`);
      return true;
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
      return false;
    } finally {
      setBusyAction(null);
    }
  }

  async function handleDeleteCollection(collectionName: string) {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({ kind: "collection" });
      await invokeCommand("delete_collection", {
        appConfig,
        collectionName,
      });
      await refreshCollections();
      setStatus(`Deleted collection "${collectionName}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleAddModToCollection(collectionName: string, mod: Mod) {
    if (!appConfig) return;
    try {
      setError(null);
      setCollectionTarget(null);
      setBusyAction({ kind: "collection" });
      await invokeCommand("add_to_collection", {
        appConfig,
        collectionName,
        modFile: mod,
      });
      if (selectedMod?.name === mod.name) {
        await refreshSelectedModCollections(selectedMod, appConfig);
      }
      setStatus(`Added ${mod.name} to "${collectionName}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleCreateAndAddCollection(
    collectionName: string,
    mod: Mod
  ) {
    if (!appConfig) return;
    try {
      setError(null);
      setCollectionTarget(null);
      setBusyAction({ kind: "collection" });
      await invokeCommand("create_collection", {
        appConfig,
        collectionName,
      });
      await invokeCommand("add_to_collection", {
        appConfig,
        collectionName,
        modFile: mod,
      });
      await refreshCollections();
      if (selectedMod?.name === mod.name) {
        await refreshSelectedModCollections(selectedMod, appConfig);
      }
      setStatus(`Created "${collectionName}" and added ${mod.name}`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleAddFolderToCollection(
    collectionName: string,
    folder: Folder,
    createFirst: boolean
  ) {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({ kind: "collection" });
      if (createFirst) {
        await invokeCommand("create_collection", {
          appConfig,
          collectionName,
        });
      }
      await invokeCommand("add_folder_to_collection", {
        appConfig,
        collectionName,
        folder,
      });
      if (createFirst) {
        await refreshCollections();
      }
      setStatus(
        `Added all mods from folder "${folder.name}" to "${collectionName}"`
      );
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  function handleSelectCollectionForTarget(
    collectionName: string,
    target: CollectionTarget,
    createFirst: boolean
  ) {
    if (target.kind === "mod") {
      if (createFirst) {
        handleCreateAndAddCollection(collectionName, target.mod);
      } else {
        handleAddModToCollection(collectionName, target.mod);
      }
      return;
    }

    setCollectionTarget(null);
    setConfirmState({
      kind: "add_folder_to_collection",
      folder: target.folder,
      collectionName,
      createCollectionFirst: createFirst,
    });
  }

  async function handleRemoveModFromCollection(
    collectionName: string,
    mod: Mod
  ) {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({ kind: "collection" });
      await invokeCommand("remove_from_collection", {
        appConfig,
        collectionName,
        modFile: mod,
      });
      if (selectedMod?.name === mod.name) {
        await refreshSelectedModCollections(selectedMod, appConfig);
      }
      setStatus(`Removed ${mod.name} from "${collectionName}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleInstallCollection(
    collection: Collection,
    clearFirst: boolean
  ) {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({ kind: "collection" });

      if (clearFirst) {
        setStatus(
          `Clearing active mods before installing "${collection.name}"...`
        );
        await invokeCommand("clear_all_mods", { appConfig });
      }

      for (let i = 0; i < collection.mods.length; i++) {
        const mod = collection.mods[i];
        setStatus(
          `Installing "${collection.name}" (${i + 1}/${collection.mods.length}): ${mod.name}...`
        );
        await invokeCommand("install_mod", {
          appConfig,
          modFile: mod,
        });
      }

      await refreshDeployedMods();
      setStatus(
        `Installed collection "${collection.name}" (${collection.mods.length} mods)`
      );
    } catch (err) {
      await refreshDeployedMods();
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleImportArchives(paths: string[]) {
    const target = currentFolderRef.current;
    const config = appConfigRef.current;
    if (!target || !config || paths.length === 0) return;

    const validPaths = paths.filter((p) => {
      const lower = p.toLowerCase();
      return (
        lower.endsWith(".zip") ||
        lower.endsWith(".rar") ||
        lower.endsWith(".7z")
      );
    });

    if (validPaths.length === 0) {
      setError("Only .zip, .rar, and .7z archives can be imported.");
      return;
    }

    try {
      isBusyRef.current = true;
      setError(null);
      setShowImport(false);
      setBusyAction({ kind: "import" });
      setStatus(
        `Importing ${validPaths.length} archive${validPaths.length > 1 ? "s" : ""} into ${target.name}...`
      );

      for (const archive of validPaths) {
        await invokeCommand("import_mod_archive", {
          appConfig: config,
          folder: target,
          archive,
        });
      }

      const [content] = await Promise.all([
        invokeCommand<LibraryItem[]>("get_items", { folder: target }),
        refreshNexusModIds(config),
      ]);
      setItems(content);
      setStatus(
        `Imported ${validPaths.length} archive${validPaths.length > 1 ? "s" : ""}`
      );
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      isBusyRef.current = false;
      setBusyAction(null);
    }
  }

  async function handleMoveMod(mod: Mod, targetFolder: Folder) {
    if (!currentFolder || targetFolder.path === currentFolder.path) return;

    try {
      setError(null);
      setModToMove(null);
      setBusyAction({ kind: "move", modPath: mod.path, modName: mod.name });
      setStatus(`Moving ${mod.name} to ${targetFolder.name}...`);

      await invokeCommand("move_mod", {
        appConfig,
        modFile: {
          name: mod.name,
          path: mod.path,
          file_type: mod.file_type,
        },
        targetFolder,
      });

      if (selectedMod?.path === mod.path) {
        setSelectedMod(null);
      }
      await reloadCurrentFolder();
      setStatus(`Moved ${mod.name} to "${targetFolder.name}"`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleOpenOnNexus(mod: Mod) {
    try {
      setError(null);
      const { url } = getNexusUrlForMod(mod.name, nexusModIds[mod.name]);
      await openUrl(url);
    } catch (err) {
      setError(formatErr(err));
    }
  }

  async function handleSaveNexusId(modName: string, nexusId: string | null) {
    if (!appConfig) return;
    try {
      setError(null);
      await invokeCommand("set_nexus_mod_id", {
        appConfig,
        modName,
        nexusId,
      });
      await refreshNexusModIds();
      setStatus(
        nexusId
          ? `Linked "${modName}" to Nexus Mod #${nexusId}`
          : `Cleared Nexus Mod ID for "${modName}"`
      );
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    }
  }

  async function handleScanFolderNexusIds(
    folder: Folder,
    recursive: boolean,
    label?: string
  ) {
    if (!appConfig) return;
    const targetLabel = label ?? folder.name;
    try {
      setError(null);
      setBusyAction({ kind: "scan" });
      setStatus(`Scanning "${targetLabel}" for Nexus Mod IDs...`);
      const beforeCount = Object.keys(nexusModIds).length;
      await invokeCommand("scan_mods_in_folder_for_nexus_id", {
        appConfig,
        folder,
        recursive,
      });
      const [ids] = await Promise.all([
        refreshNexusModIds(),
        reloadCurrentFolder(),
      ]);
      const afterCount = Object.keys(ids).length;
      const added = Math.max(0, afterCount - beforeCount);
      setStatus(
        added > 0
          ? `Scanned "${targetLabel}" — linked ${added} new Nexus ID${added === 1 ? "" : "s"} (${afterCount} total)`
          : `Scanned "${targetLabel}" — ${afterCount} Nexus ID${afterCount === 1 ? "" : "s"} tracked`
      );
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleScanModNexusId(mod: Mod) {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({ kind: "scan" });
      setStatus(`Scanning "${mod.name}" for Nexus Mod ID...`);
      await invokeCommand("scan_mod_for_nexus_id", {
        appConfig,
        modFile: {
          name: mod.name,
          path: mod.path,
          file_type: mod.file_type,
        },
      });
      const ids = await refreshNexusModIds();
      const detectedId = ids[mod.name];
      setStatus(
        detectedId
          ? `Linked "${mod.name}" to Nexus Mod #${detectedId}`
          : `No Nexus Mod ID found in filename for "${mod.name}"`
      );
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleUpdateModArchive(existingMod: Mod, archivePath: string) {
    const config = appConfigRef.current;
    if (!config) return;
    const lower = archivePath.toLowerCase();
    if (
      !lower.endsWith(".zip") &&
      !lower.endsWith(".rar") &&
      !lower.endsWith(".7z")
    ) {
      setError("Only .zip, .rar, and .7z archives can be used to update a mod.");
      return;
    }

    try {
      isBusyRef.current = true;
      setError(null);
      setModToUpdate(null);
      setDroppedUpdatePath(null);
      setBusyAction({
        kind: "update",
        modPath: existingMod.path,
        modName: existingMod.name,
      });
      setStatus(`Updating archive for ${existingMod.name}...`);

      await invokeCommand("update_mod_archive", {
        appConfig: config,
        existingMod: {
          name: existingMod.name,
          path: existingMod.path,
          file_type: existingMod.file_type,
        },
        archive: archivePath,
      });

      const targetFolder = currentFolderRef.current;
      const [content] = await Promise.all([
        targetFolder
          ? invokeCommand<LibraryItem[]>("get_items", { folder: targetFolder })
          : Promise.resolve<LibraryItem[] | null>(null),
        refreshDeployedMods(config),
        refreshNexusModIds(config),
      ]);

      if (content) {
        setItems(content);
      }
      if (selectedMod?.path === existingMod.path) {
        setSelectedMod(null);
      }
      setStatus(`Updated archive for ${existingMod.name}`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      isBusyRef.current = false;
      setBusyAction(null);
    }
  }

  async function handleInstallMod(mod: Mod) {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({ kind: "install", modPath: mod.path, modName: mod.name });
      setStatus(`Unpacking & installing ${mod.name}...`);
      await invokeCommand("install_mod", {
        appConfig,
        modFile: {
          name: mod.name,
          path: mod.path,
          file_type: mod.file_type,
        },
      });
      await refreshDeployedMods();
      setStatus(`Installed ${mod.name}`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleUninstallMod(mod: Mod) {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({
        kind: "uninstall",
        modPath: mod.path,
        modName: mod.name,
      });
      setStatus(`Uninstalling ${mod.name}...`);
      await invokeCommand("uninstall_mod", {
        appConfig,
        modFile: {
          name: mod.name,
          path: mod.path,
          file_type: mod.file_type,
        },
      });
      await refreshDeployedMods();
      setStatus(`Uninstalled ${mod.name}`);
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleClearAllMods() {
    if (!appConfig) return;
    try {
      setError(null);
      setBusyAction({ kind: "clear" });
      setStatus("Clearing all deployed mods...");
      await invokeCommand("clear_all_mods", {
        appConfig,
      });
      await refreshDeployedMods();
      setStatus("Cleared all mods from game directory");
    } catch (err) {
      setStatus(null);
      setError(formatErr(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function openFolder(folder: Folder, pushToStack = true) {
    try {
      setIsLoadingFolder(true);
      setError(null);
      const content = await invokeCommand<LibraryItem[]>("get_items", {
        folder,
      });
      setItems(content);
      setSelectedMod(null);
      if (pushToStack) {
        setFolderStack((prev) => [...prev, folder]);
      }
    } catch (err) {
      setError(formatErr(err));
    } finally {
      setIsLoadingFolder(false);
    }
  }

  async function handleRefresh() {
    if (!appConfig) return;
    if (!currentFolder) {
      await loadLibraryForConfig(appConfig);
      return;
    }
    await Promise.all([
      openFolder(currentFolder, false),
      refreshDeployedMods(),
      refreshCollections(),
      refreshNexusModIds(),
    ]);
  }

  async function goBack() {
    if (folderStack.length <= 1 || isLoadingFolder) return;
    const nextStack = folderStack.slice(0, -1);
    const parent = nextStack[nextStack.length - 1];
    setFolderStack(nextStack);
    await openFolder(parent, false);
  }

  // Load persisted AppConfig on startup; if none exists yet, open first-run setup!
  useEffect(() => {
    async function init() {
      try {
        const saved = await invokeCommand<AppConfig>("load_app_config");
        setAppConfig(saved);
        await loadLibraryForConfig(saved);
      } catch {
        setShowSettings(true);
      } finally {
        setIsInitializing(false);
      }
    }

    init();
  }, []);

  // Native OS file drag & drop into currentFolder (only active on Library tab)
  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;

    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (
          cancelled ||
          draggedModRef.current ||
          activeTabRef.current !== "library"
        ) {
          return;
        }

        if (event.payload.type === "enter") {
          if (event.payload.paths.length > 0) {
            setIsDraggingExternal(true);
          }
        } else if (event.payload.type === "leave") {
          setIsDraggingExternal(false);
        } else if (event.payload.type === "drop") {
          setIsDraggingExternal(false);
          if (!isBusyRef.current && event.payload.paths.length > 0) {
            if (modToUpdateRef.current) {
              setDroppedUpdatePath(event.payload.paths[0]);
            } else {
              handleImportArchives(event.payload.paths);
            }
          }
        }
      })
      .then((fn) => {
        if (cancelled) {
          fn();
        } else {
          unlisten = fn;
        }
      });

    return () => {
      cancelled = true;
      if (unlisten) unlisten();
    };
  }, []);

  return (
    <main className="app">
      {isDraggingExternal && currentFolder && activeTab === "library" && (
        <div className="drag-overlay">
          <div className="drag-overlay-box">
            {modToUpdate ? (
              <>
                <span className="eyebrow">DROP ARCHIVE TO REPLACE</span>
                <h2>Update "{modToUpdate.name}"</h2>
                <span className="current-path">{modToUpdate.path}</span>
              </>
            ) : (
              <>
                <span className="eyebrow">DROP ARCHIVES TO IMPORT</span>
                <h2>Import into "{currentFolder.name}"</h2>
                <span className="current-path">{currentFolder.path}</span>
              </>
            )}
          </div>
        </div>
      )}

      <header className="topbar">
        <div className="title-block">
          <span className="eyebrow">CYBERPUNK 2077 // MOD MANAGER</span>
          <div className="nav-tabs">
            <button
              className={`nav-tab ${activeTab === "library" ? "nav-tab-active" : ""}`}
              onClick={() => setActiveTab("library")}
              disabled={!appConfig}
            >
              Mod Library
            </button>
            <button
              className={`nav-tab ${
                activeTab === "collections" ? "nav-tab-active" : ""
              }`}
              onClick={() => setActiveTab("collections")}
              disabled={!appConfig}
            >
              Collections
              <span className="tab-count">{collections.length}</span>
            </button>
          </div>
        </div>

        <div className="topbar-actions">
          <span className="deployed-counter">{deployedMods.size} Active</span>
          {currentFolder && activeTab === "library" && (
            <button
              className="btn btn-accent"
              disabled={isBusy}
              onClick={() => setShowImport(true)}
            >
              {busyAction?.kind === "import" ? (
                <span className="btn-busy">
                  <span className="spinner" /> Importing...
                </span>
              ) : (
                "+ Import Mod"
              )}
            </button>
          )}
          <button
            className="btn btn-danger"
            disabled={deployedMods.size === 0 || isBusy || !appConfig}
            onClick={handleClearAllMods}
          >
            {busyAction?.kind === "clear" ? (
              <span className="btn-busy">
                <span className="spinner" /> Clearing...
              </span>
            ) : (
              "Clear All Mods"
            )}
          </button>
          <button
            className="btn"
            disabled={isBusy || !appConfig}
            onClick={handleRefresh}
          >
            {isLoadingFolder ? (
              <span className="btn-busy">
                <span className="spinner" /> Loading
              </span>
            ) : (
              "Refresh"
            )}
          </button>
          <button
            className="btn"
            disabled={busyAction !== null}
            onClick={() => {
              setSettingsError(null);
              setShowSettings(true);
            }}
          >
            Settings
          </button>
        </div>
      </header>

      {error && (
        <div className="error-banner">
          <span>Rust Error: {error}</span>
          <button
            type="button"
            className="banner-dismiss"
            onClick={() => setError(null)}
            aria-label="Dismiss error"
          >
            ✕
          </button>
        </div>
      )}

      {status && (
        <div className="status-banner">
          <span className="banner-content">
            {busyAction !== null && <span className="spinner" />}
            <span>{status}</span>
          </span>
          {busyAction === null && (
            <button
              type="button"
              className="banner-dismiss"
              onClick={() => setStatus(null)}
              aria-label="Dismiss message"
            >
              ✕
            </button>
          )}
        </div>
      )}

      {isInitializing ? (
        <div className="empty-state">
          <span className="btn-busy">
            <span className="spinner" /> Loading configuration...
          </span>
        </div>
      ) : !appConfig ? (
        <div className="empty-state">
          Configure your Cyberpunk 2077 and Mods Library paths in Settings to
          begin.
        </div>
      ) : activeTab === "library" ? (
        <>
          <div className={`pathbar ${isBusy ? "pathbar-busy" : ""}`}>
            <button
              className={`btn ${
                parentFolder && dropTargetPath === parentFolder.path
                  ? "drop-target-active"
                  : ""
              }`}
              disabled={folderStack.length <= 1 || isLoadingFolder}
              onClick={goBack}
              onDragOver={(e) => {
                if (!draggedMod || !parentFolder) return;
                e.preventDefault();
                setDropTargetPath(parentFolder.path);
              }}
              onDragLeave={() => {
                if (parentFolder && dropTargetPath === parentFolder.path) {
                  setDropTargetPath(null);
                }
              }}
              onDrop={(e) => {
                if (!draggedMod || !parentFolder) return;
                e.preventDefault();
                const mod = draggedMod;
                setDraggedMod(null);
                setDropTargetPath(null);
                handleMoveMod(mod, parentFolder);
              }}
              title={
                parentFolder
                  ? `Click to go back, or drop a mod here to move to "${parentFolder.name}"`
                  : undefined
              }
            >
              ← Back
            </button>
            <span className="current-path">
              {currentFolder ? currentFolder.path : appConfig.base_path}
            </span>
            {currentFolder && (
              <div className="pathbar-actions">
                <button
                  className="btn pathbar-new-folder"
                  disabled={isBusy}
                  onClick={() => setPromptState({ kind: "create_folder" })}
                >
                  + New Folder
                </button>
                <div
                  className="menu-anchor"
                  onClick={(e) => e.stopPropagation()}
                >
                  <button
                    type="button"
                    className="btn btn-icon"
                    disabled={isBusy}
                    onClick={() =>
                      setOpenMenuPath(
                        openMenuPath === "__pathbar_menu__"
                          ? null
                          : "__pathbar_menu__"
                      )
                    }
                    title="Library tools & Nexus ID scanning"
                  >
                    ⋯
                  </button>
                  {openMenuPath === "__pathbar_menu__" && (
                    <div className="dropdown-menu dropdown-menu-wide">
                      <button
                        type="button"
                        className="dropdown-item"
                        onClick={() => {
                          setOpenMenuPath(null);
                          handleScanFolderNexusIds(
                            currentFolder,
                            false,
                            folderStack.length === 1
                              ? "root folder"
                              : currentFolder.name
                          );
                        }}
                      >
                        Scan This Folder (Nexus IDs)
                      </button>
                      {folderStack.length > 1 && (
                        <button
                          type="button"
                          className="dropdown-item"
                          onClick={() => {
                            setOpenMenuPath(null);
                            handleScanFolderNexusIds(
                              currentFolder,
                              true,
                              `${currentFolder.name} + subfolders`
                            );
                          }}
                        >
                          Scan Folder &amp; Subfolders (Nexus IDs)
                        </button>
                      )}
                      {folderStack[0] && (
                        <>
                          <div className="dropdown-divider" />
                          <button
                            type="button"
                            className="dropdown-item"
                            onClick={() => {
                              setOpenMenuPath(null);
                              handleScanFolderNexusIds(
                                folderStack[0],
                                true,
                                "entire library"
                              );
                            }}
                          >
                            Rescan Entire Library (Nexus IDs)
                          </button>
                        </>
                      )}
                    </div>
                  )}
                </div>
              </div>
            )}
            {isBusy && (
              <div className="pathbar-progress-clip">
                <div className="progress-line" />
              </div>
            )}
          </div>

          <div
            className={`library-content ${
              selectedMod ? "library-content-with-inspector" : ""
            }`}
          >
            <ul
              className={`item-list ${isLoadingFolder ? "item-list-loading" : ""}`}
            >
            {isLoadingFolder && items.length === 0 && (
              <li className="empty-state">
                <span className="btn-busy">
                  <span className="spinner" /> Scanning folder...
                </span>
              </li>
            )}

            {!isLoadingFolder && items.length === 0 && !error && (
              <li className="empty-state">
                No folders or mods found here. Create a folder or drag & drop a
                .zip / .rar / .7z archive to import!
              </li>
            )}

            {items.map((item) => {
              if (item.type === "folder") {
                const folderObj: Folder = { name: item.name, path: item.path };
                const isDropTarget = dropTargetPath === item.path;
                const isMenuOpen = openMenuPath === item.path;

                return (
                  <li
                    key={item.path}
                    className={`item-row folder-row ${
                      isDropTarget ? "drop-target-active" : ""
                    }`}
                    onClick={() => {
                      if (!isLoadingFolder) {
                        openFolder(folderObj);
                      }
                    }}
                    onDragOver={(e) => {
                      if (!draggedMod) return;
                      e.preventDefault();
                      setDropTargetPath(item.path);
                    }}
                    onDragLeave={() => {
                      if (dropTargetPath === item.path) {
                        setDropTargetPath(null);
                      }
                    }}
                    onDrop={(e) => {
                      if (!draggedMod) return;
                      e.preventDefault();
                      const mod = draggedMod;
                      setDraggedMod(null);
                      setDropTargetPath(null);
                      handleMoveMod(mod, folderObj);
                    }}
                  >
                    <span className="badge folder-badge">DIR</span>
                    <span className="item-name">{item.name}</span>
                    <span className="item-action">
                      {isDropTarget ? "Drop to Move Here" : "Open →"}
                    </span>
                    <div
                      className="row-actions"
                      onClick={(e) => e.stopPropagation()}
                    >
                      <button
                        type="button"
                        className="btn"
                        disabled={isBusy}
                        onClick={() =>
                          setCollectionTarget({
                            kind: "folder",
                            folder: folderObj,
                          })
                        }
                        title="Add all mods inside this folder to a Collection"
                      >
                        + Pack
                      </button>
                      <div className="menu-anchor">
                        <button
                          type="button"
                          className="btn btn-icon"
                          disabled={isBusy}
                          onClick={() =>
                            setOpenMenuPath(isMenuOpen ? null : item.path)
                          }
                          title="Folder options"
                        >
                          ⋯
                        </button>
                        {isMenuOpen && (
                          <div className="dropdown-menu">
                            <button
                              type="button"
                              className="dropdown-item"
                              onClick={() => {
                                setOpenMenuPath(null);
                                setCollectionTarget({
                                  kind: "folder",
                                  folder: folderObj,
                                });
                              }}
                            >
                              Add Folder to Pack...
                            </button>
                            <button
                              type="button"
                              className="dropdown-item"
                              onClick={() => {
                                setOpenMenuPath(null);
                                handleScanFolderNexusIds(folderObj, true);
                              }}
                            >
                              Scan Folder for Nexus IDs
                            </button>
                            <button
                              type="button"
                              className="dropdown-item"
                              onClick={() => {
                                setOpenMenuPath(null);
                                setPromptState({
                                  kind: "rename_folder",
                                  folder: folderObj,
                                });
                              }}
                            >
                              Rename Folder
                            </button>
                            <button
                              type="button"
                              className="dropdown-item dropdown-item-danger"
                              onClick={() => {
                                setOpenMenuPath(null);
                                setConfirmState({
                                  kind: "delete_folder",
                                  folder: folderObj,
                                });
                              }}
                            >
                              Delete Folder
                            </button>
                          </div>
                        )}
                      </div>
                    </div>
                  </li>
                );
              }

              const modObj: Mod = {
                name: item.name,
                path: item.path,
                file_type: item.file_type,
              };
              const isInstalled = deployedMods.has(item.name);
              const isInstallingThis =
                busyAction?.kind === "install" &&
                busyAction.modPath === item.path;
              const isUninstallingThis =
                busyAction?.kind === "uninstall" &&
                busyAction.modPath === item.path;
              const isMovingThis =
                busyAction?.kind === "move" && busyAction.modPath === item.path;
              const isUpdatingThis =
                busyAction?.kind === "update" &&
                busyAction.modPath === item.path;
              const isSelected = selectedMod?.path === item.path;
              const isDraggingThis = draggedMod?.path === item.path;
              const isMenuOpen = openMenuPath === item.path;

              return (
                <li
                  key={item.path}
                  draggable={busyAction === null}
                  onClick={() =>
                    setSelectedMod(isSelected ? null : modObj)
                  }
                  onDragStart={(e) => {
                    e.dataTransfer.effectAllowed = "move";
                    e.dataTransfer.setData("text/plain", item.path);
                    setDraggedMod(modObj);
                  }}
                  onDragEnd={() => {
                    setDraggedMod(null);
                    setDropTargetPath(null);
                  }}
                  className={`item-row mod-row ${
                    isInstalled ? "mod-row-installed" : ""
                  } ${isSelected ? "mod-row-selected" : ""} ${
                    isDraggingThis ? "mod-row-dragging" : ""
                  }`}
                >
                  <span
                    className="drag-handle"
                    title="Drag onto a folder to move"
                  >
                    ⋮⋮
                  </span>
                  <span className="badge mod-badge">
                    {formatModFileType(item.file_type)}
                  </span>
                  <span className="item-name" title={item.name}>
                    {isUpdatingThis
                      ? `Updating ${item.name}...`
                      : isMovingThis
                        ? `Moving ${item.name}...`
                        : item.name}
                  </span>
                  {isInstalled && (
                    <span className="badge installed-badge">INSTALLED</span>
                  )}
                  <div
                    className="row-actions"
                    onClick={(e) => e.stopPropagation()}
                  >
                    <button
                      className="btn"
                      disabled={busyAction !== null}
                      onClick={() =>
                        setCollectionTarget({ kind: "mod", mod: modObj })
                      }
                      title="Add this mod to a Collection"
                    >
                      + Pack
                    </button>
                    <button
                      className={`btn ${isInstalled ? "" : "btn-accent"}`}
                      disabled={busyAction !== null}
                      onClick={() => handleInstallMod(modObj)}
                    >
                      {isInstallingThis ? (
                        <span className="btn-busy">
                          <span className="spinner" /> Installing...
                        </span>
                      ) : isInstalled ? (
                        "Reinstall"
                      ) : (
                        "Install"
                      )}
                    </button>
                    {isInstalled && (
                      <button
                        className="btn btn-danger"
                        disabled={busyAction !== null}
                        onClick={() => handleUninstallMod(modObj)}
                      >
                        {isUninstallingThis ? (
                          <span className="btn-busy">
                            <span className="spinner" /> Removing...
                          </span>
                        ) : (
                          "Uninstall"
                        )}
                      </button>
                    )}

                    <div
                      className="menu-anchor"
                      onClick={(e) => e.stopPropagation()}
                    >
                      <button
                        type="button"
                        className="btn btn-icon"
                        disabled={busyAction !== null}
                        onClick={() =>
                          setOpenMenuPath(isMenuOpen ? null : item.path)
                        }
                        title="More mod actions"
                      >
                        ⋯
                      </button>
                      {isMenuOpen && (
                        <div className="dropdown-menu">
                          <button
                            type="button"
                            className="dropdown-item"
                            onClick={() => {
                              setOpenMenuPath(null);
                              handleOpenOnNexus(modObj);
                            }}
                            title={
                              getNexusUrlForMod(
                                modObj.name,
                                nexusModIds[modObj.name]
                              ).url
                            }
                          >
                            {
                              getNexusUrlForMod(
                                modObj.name,
                                nexusModIds[modObj.name]
                              ).label
                            }
                          </button>
                          <button
                            type="button"
                            className="dropdown-item"
                            onClick={() => {
                              setOpenMenuPath(null);
                              handleScanModNexusId(modObj);
                            }}
                          >
                            Scan for Nexus ID
                          </button>
                          <button
                            type="button"
                            className="dropdown-item"
                            onClick={() => {
                              setOpenMenuPath(null);
                              setModToUpdate(modObj);
                            }}
                          >
                            Update Archive...
                          </button>
                          <button
                            type="button"
                            className="dropdown-item"
                            onClick={() => {
                              setOpenMenuPath(null);
                              setModToMove(modObj);
                            }}
                          >
                            Move to Folder...
                          </button>
                          <button
                            type="button"
                            className="dropdown-item"
                            disabled={isInstalled}
                            title={
                              isInstalled
                                ? "Uninstall this mod before renaming it"
                                : undefined
                            }
                            onClick={() => {
                              if (isInstalled) return;
                              setOpenMenuPath(null);
                              setPromptState({
                                kind: "rename_mod",
                                mod: modObj,
                              });
                            }}
                          >
                            Rename Mod{isInstalled ? " (Active)" : ""}
                          </button>
                          <button
                            type="button"
                            className="dropdown-item dropdown-item-danger"
                            disabled={isInstalled}
                            title={
                              isInstalled
                                ? "Uninstall this mod before deleting it"
                                : undefined
                            }
                            onClick={() => {
                              if (isInstalled) return;
                              setOpenMenuPath(null);
                              setConfirmState({
                                kind: "delete_mod",
                                mod: modObj,
                              });
                            }}
                          >
                            Delete Archive{isInstalled ? " (Active)" : ""}
                          </button>
                        </div>
                      )}
                    </div>
                  </div>
                </li>
              );
            })}
            </ul>

            {selectedMod && (
              <ModInspector
                mod={selectedMod}
                isInstalled={deployedMods.has(selectedMod.name)}
                savedNexusId={nexusModIds[selectedMod.name]}
                collections={selectedModCollections}
                isLoadingCollections={isLoadingModCollections}
                isBusy={isBusy}
                onClose={() => setSelectedMod(null)}
                onInstall={handleInstallMod}
                onUninstall={handleUninstallMod}
                onUpdateArchive={(m) => setModToUpdate(m)}
                onOpenOnNexus={handleOpenOnNexus}
                onSaveNexusId={handleSaveNexusId}
                onScanNexusId={handleScanModNexusId}
                onAddToCollection={(m) =>
                  setCollectionTarget({ kind: "mod", mod: m })
                }
                onRemoveFromCollection={handleRemoveModFromCollection}
                onOpenCollection={(name) => {
                  setJumpToCollection(name);
                  setActiveTab("collections");
                }}
              />
            )}
          </div>
        </>
      ) : (
        <CollectionsView
          appConfig={appConfig}
          collections={collections}
          initialSelectedName={jumpToCollection}
          deployedMods={deployedMods}
          isBusy={isBusy}
          onCreateCollection={handleCreateCollection}
          onRenameCollection={handleRenameCollection}
          onDeleteCollection={handleDeleteCollection}
          onRemoveModFromCollection={handleRemoveModFromCollection}
          onInstallCollection={handleInstallCollection}
          onError={(msg) => setError(msg)}
        />
      )}

      {promptState?.kind === "create_folder" && currentFolder && (
        <TextPromptModal
          eyebrow="LIBRARY // NEW FOLDER"
          title={`Create Folder in "${currentFolder.name}"`}
          label="Folder Name"
          placeholder="e.g. Clothing, Vehicles, Core Frameworks..."
          submitLabel="Create Folder"
          onSubmit={handleCreateFolder}
          onClose={() => setPromptState(null)}
        />
      )}

      {promptState?.kind === "rename_folder" && (
        <TextPromptModal
          eyebrow="LIBRARY // RENAME FOLDER"
          title={`Rename "${promptState.folder.name}"`}
          label="New Folder Name"
          initialValue={promptState.folder.name}
          submitLabel="Rename"
          onSubmit={(newName) => handleRenameFolder(promptState.folder, newName)}
          onClose={() => setPromptState(null)}
        />
      )}

      {promptState?.kind === "rename_mod" && (
        <TextPromptModal
          eyebrow="LIBRARY // RENAME MOD"
          title={`Rename "${promptState.mod.name}"`}
          label={`New Archive Name (.${
            promptState.mod.file_type.type === "sevenz"
              ? "7z"
              : promptState.mod.file_type.type
          })`}
          initialValue={promptState.mod.name}
          hint="The file extension is preserved automatically."
          submitLabel="Rename"
          onSubmit={(newName) => handleRenameMod(promptState.mod, newName)}
          onClose={() => setPromptState(null)}
        />
      )}

      {confirmState?.kind === "delete_folder" && (
        <ConfirmModal
          eyebrow="DANGER // DELETE FOLDER"
          title={`Delete "${confirmState.folder.name}"?`}
          message={`This will permanently delete "${confirmState.folder.name}" and all mod archives inside it from disk.`}
          confirmLabel="Delete Folder"
          onConfirm={() => handleDeleteFolder(confirmState.folder)}
          onClose={() => setConfirmState(null)}
        />
      )}

      {confirmState?.kind === "delete_mod" && (
        <ConfirmModal
          eyebrow="DANGER // DELETE ARCHIVE"
          title={`Delete "${confirmState.mod.name}"?`}
          message={`This will permanently delete the archive for "${confirmState.mod.name}" from your library folder.`}
          confirmLabel="Delete Archive"
          onConfirm={() => handleDeleteMod(confirmState.mod)}
          onClose={() => setConfirmState(null)}
        />
      )}

      {confirmState?.kind === "add_folder_to_collection" && (
        <ConfirmModal
          eyebrow="COLLECTIONS // BULK ADD FOLDER"
          title={`Add all of "${confirmState.folder.name}" to "${confirmState.collectionName}"?`}
          message={`This will recursively add every mod archive inside "${confirmState.folder.name}" (including any nested subfolders) to the "${confirmState.collectionName}" collection.`}
          confirmLabel="Add All Mods"
          variant="accent"
          onConfirm={() =>
            handleAddFolderToCollection(
              confirmState.collectionName,
              confirmState.folder,
              confirmState.createCollectionFirst
            )
          }
          onClose={() => setConfirmState(null)}
        />
      )}

      {collectionTarget && (
        <AddToCollectionModal
          target={collectionTarget}
          collections={collections}
          onSelectExisting={(name, target) =>
            handleSelectCollectionForTarget(name, target, false)
          }
          onCreateAndSelect={(name, target) =>
            handleSelectCollectionForTarget(name, target, true)
          }
          onClose={() => setCollectionTarget(null)}
        />
      )}

      {modToUpdate && (
        <UpdateModModal
          mod={modToUpdate}
          isInstalled={deployedMods.has(modToUpdate.name)}
          droppedPath={droppedUpdatePath}
          onUpdate={handleUpdateModArchive}
          onClose={() => {
            setModToUpdate(null);
            setDroppedUpdatePath(null);
          }}
        />
      )}

      {modToMove && currentFolder && appConfig && (
        <MoveModModal
          appConfig={appConfig}
          mod={modToMove}
          currentModFolder={currentFolder}
          onMove={handleMoveMod}
          onClose={() => setModToMove(null)}
        />
      )}

      {showImport && currentFolder && (
        <ImportModal
          targetFolder={currentFolder}
          onImportPaths={handleImportArchives}
          onClose={() => setShowImport(false)}
        />
      )}

      {showSettings && (
        <SettingsModal
          config={appConfig}
          isFirstRun={appConfig === null}
          isSaving={busyAction?.kind === "settings"}
          errorMessage={settingsError}
          onSave={handleSaveSettings}
          onClose={() => setShowSettings(false)}
        />
      )}
    </main>
  );
}

export default App;
