import readline from "node:readline";
import process from "node:process";
import {
  Driver,
  ExclusionStrategy,
  InclusionStrategy,
  libVersion,
  parseQRCodeString,
} from "zwave-js";

let driver;
let inclusionPin = "";
let shuttingDown = false;

function emit(message) {
  process.stdout.write(`${JSON.stringify(message)}\n`);
}

function errorMessage(error) {
  return error instanceof Error ? error.message : String(error);
}

function serializableValue(value) {
  if (value === undefined || value === null) return null;
  if (["boolean", "number", "string"].includes(typeof value)) return value;
  if (typeof value === "bigint") return Number(value);
  if (value instanceof Uint8Array) return Buffer.from(value).toString("hex");
  if (Array.isArray(value)) return value.map(serializableValue);
  if (typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, serializableValue(item)]));
  }
  return String(value);
}

function valueDescription(node, valueId, explicitValue) {
  const metadata = node.getValueMetadata(valueId);
  return {
    value_id: {
      command_class: valueId.commandClass,
      command_class_name: valueId.commandClassName,
      endpoint: valueId.endpoint ?? 0,
      property: valueId.property,
      property_name: valueId.propertyName ?? null,
      property_key: valueId.propertyKey ?? null,
      property_key_name: valueId.propertyKeyName ?? null,
    },
    value: serializableValue(explicitValue === undefined ? node.getValue(valueId) : explicitValue),
    metadata: {
      type: metadata.type,
      readable: metadata.readable,
      writable: metadata.writeable,
      label: metadata.label ?? null,
      description: metadata.description ?? null,
      unit: metadata.unit ?? null,
      min: metadata.min ?? null,
      max: metadata.max ?? null,
      states: metadata.states ?? null,
      stateful: metadata.stateful ?? true,
      secret: metadata.secret ?? false,
    },
  };
}

function nodeDescription(node, includeValues = true) {
  return {
    node_id: node.id,
    name: node.name ?? node.label ?? `Z-Wave device ${node.id}`,
    location: node.location ?? null,
    manufacturer: node.manufacturer ?? null,
    model: node.label ?? null,
    manufacturer_id: node.manufacturerId ?? null,
    product_type: node.productType ?? null,
    product_id: node.productId ?? null,
    firmware_version: node.firmwareVersion ?? null,
    status: node.status,
    ready: node.ready,
    highest_security_class: node.getHighestSecurityClass() ?? null,
    values: includeValues ? node
      .getDefinedValueIDs()
      .filter((valueId) => !node.getValueMetadata(valueId).secret)
      .map((valueId) => valueDescription(node, valueId)) : [],
  };
}

function emitNode(node) {
  emit({ type: "node", node: nodeDescription(node) });
}

function attachNode(node) {
  node.on("ready", emitNode);
  node.on("interview completed", emitNode);
  node.on("value added", (_current, args) => {
    emit({ type: "value", node: nodeDescription(node, false), ...valueDescription(node, args, args.newValue) });
  });
  node.on("value updated", (_current, args) => {
    emit({ type: "value", node: nodeDescription(node, false), ...valueDescription(node, args, args.newValue) });
  });
  node.on("value notification", (_current, args) => {
    emit({ type: "value", node: nodeDescription(node, false), ...valueDescription(node, args, args.value), event: true });
  });
  for (const event of ["alive", "dead", "wake up", "sleep"]) {
    node.on(event, () => emit({ type: "availability", node_id: node.id, status: node.status, ready: node.ready }));
  }
}

function decodeKey(value, label) {
  if (!/^[0-9a-fA-F]{32}$/.test(value ?? "")) throw new Error(`${label} must be a 16-byte hexadecimal key`);
  return Buffer.from(value, "hex");
}

async function start(config) {
  const cacheDir = config.cache_dir;
  driver = new Driver(config.serial_port, {
    storage: { cacheDir, lockDir: cacheDir, throttle: "normal" },
    logConfig: { enabled: false },
    emitValueUpdateAfterSetValue: true,
    securityKeys: {
      S2_AccessControl: decodeKey(config.s2_access_control_key, "S2 Access Control key"),
      S2_Authenticated: decodeKey(config.s2_authenticated_key, "S2 Authenticated key"),
      S2_Unauthenticated: decodeKey(config.s2_unauthenticated_key, "S2 Unauthenticated key"),
      S0_Legacy: decodeKey(config.s0_legacy_key, "S0 legacy key"),
    },
    securityKeysLongRange: {
      S2_AccessControl: decodeKey(config.s2_lr_access_control_key, "Long Range S2 Access Control key"),
      S2_Authenticated: decodeKey(config.s2_lr_authenticated_key, "Long Range S2 Authenticated key"),
    },
    inclusionUserCallbacks: {
      grantSecurityClasses: async (requested) => ({
        securityClasses: requested.securityClasses,
        clientSideAuth: false,
      }),
      validateDSKAndEnterPIN: async (partialDsk) => {
        emit({ type: "dsk", partial_dsk: partialDsk, pin_required: true });
        return /^\d{5}$/.test(inclusionPin) ? inclusionPin : false;
      },
      abort: () => emit({ type: "operation", operation: "inclusion", state: "aborted" }),
    },
  });

  driver.on("error", (error) => emit({ type: "error", error: errorMessage(error) }));
  driver.on("driver ready", () => {
    const controller = driver.controller;
    controller.on("node added", (node, result) => {
      attachNode(node);
      emit({ type: "node_added", node: nodeDescription(node), low_security: result.lowSecurity === true });
    });
    controller.on("node removed", (node) => emit({ type: "node_removed", node_id: node.id }));
    controller.on("inclusion started", () => emit({ type: "operation", operation: "inclusion", state: "started" }));
    controller.on("inclusion stopped", () => emit({ type: "operation", operation: "inclusion", state: "stopped" }));
    controller.on("inclusion failed", () => emit({ type: "operation", operation: "inclusion", state: "failed" }));
    controller.on("exclusion started", () => emit({ type: "operation", operation: "exclusion", state: "started" }));
    controller.on("exclusion stopped", () => emit({ type: "operation", operation: "exclusion", state: "stopped" }));
    controller.on("exclusion failed", () => emit({ type: "operation", operation: "exclusion", state: "failed" }));
    for (const node of controller.nodes.values()) attachNode(node);
    emit({
      type: "ready",
      driver_version: libVersion,
      home_id: controller.homeId,
      controller_node_id: controller.ownNodeId,
      firmware_version: controller.firmwareVersion,
      sdk_version: controller.sdkVersion,
      node_count: controller.nodes.size,
      nodes: [...controller.nodes.values()].map(nodeDescription),
    });
  });
  await driver.start();
}

async function handle(command) {
  const id = command.id ?? null;
  if (command.op === "configure") {
    await start(command);
    emit({ type: "response", id, ok: true });
    return;
  }
  if (!driver?.ready) throw new Error("Z-Wave driver is not ready");
  const controller = driver.controller;
  let result = null;
  switch (command.op) {
    case "include":
      inclusionPin = command.pin ?? "";
      result = await controller.beginInclusion({ strategy: InclusionStrategy.Default });
      break;
    case "exclude":
      result = await controller.beginExclusion({ strategy: ExclusionStrategy.Unprovision });
      break;
    case "stop_operation":
      result = (await controller.stopInclusion()) || (await controller.stopExclusion());
      break;
    case "provision_smartstart": {
      const provision = parseQRCodeString(command.qr_code);
      controller.provisionSmartStartNode(provision);
      result = { dsk: provision.dsk, security_classes: provision.securityClasses };
      break;
    }
    case "unprovision_smartstart":
      controller.unprovisionSmartStartNode(command.dsk_or_node_id);
      result = true;
      break;
    case "set": {
      const node = controller.nodes.get(command.node_id);
      result = await node.setValue({
        commandClass: command.value_id.command_class,
        endpoint: command.value_id.endpoint,
        property: command.value_id.property,
        propertyKey: command.value_id.property_key ?? undefined,
      }, command.value);
      break;
    }
    case "ping":
      result = await controller.nodes.get(command.node_id).ping(true);
      break;
    case "refresh_node":
      controller.nodes.get(command.node_id).refreshInfo();
      result = true;
      break;
    case "heal":
      result = controller.beginRebuildingRoutes();
      break;
    case "backup": {
      const bytes = await controller.backupNVMRaw();
      result = { data: Buffer.from(bytes).toString("base64") };
      break;
    }
    case "restore":
      await controller.restoreNVM(Buffer.from(command.data, "base64"));
      result = true;
      break;
    case "shutdown":
      shuttingDown = true;
      await driver.destroy();
      result = true;
      break;
    default:
      throw new Error(`Unknown operation: ${command.op}`);
  }
  emit({ type: "response", id, ok: true, result: serializableValue(result) });
  if (shuttingDown) process.exit(0);
}

const lines = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
lines.on("line", (line) => {
  let command;
  try {
    command = JSON.parse(line);
  } catch (error) {
    emit({ type: "response", id: null, ok: false, error: `Invalid JSON: ${errorMessage(error)}` });
    return;
  }
  handle(command).catch((error) => emit({ type: "response", id: command.id ?? null, ok: false, error: errorMessage(error) }));
});

process.on("SIGTERM", async () => {
  if (driver) await driver.destroy().catch(() => undefined);
  process.exit(0);
});
