import init, { World } from "./pkg/meatware.js";

let world = null;
let running = false;
let timer = 0;
let frame = 0;
let params = null;

function applyParameters(p) {
  world.set_coupling(p.coupling);
  world.set_alignment(p.alignment);
  world.set_noise(p.noise);
  world.set_radius(p.radius);
  world.set_motion(p.motion);
  world.set_damping(p.damping);
}
function snapshot() {
  if (!world) return;
  const positions = Float32Array.from(world.positions());
  const channels = Float32Array.from(world.channels());
  const velocities = Float32Array.from(world.velocities());
  const edges = Float32Array.from(world.relation_edges());
  const metrics = Float32Array.from(world.metrics());
  const structure = Float32Array.from(world.structure_metrics());
  const payload = {type:"snapshot", count:world.count(), tick:world.tick(),
    relations:world.relation_count(), positions, channels, velocities, edges, metrics, structure};
  postMessage(payload, [positions.buffer, channels.buffer, velocities.buffer, edges.buffer, metrics.buffer, structure.buffer]);
}
function schedule() {
  if (!running) return;
  timer = setTimeout(() => {
    try {
      world.step(1);
      frame++;
      if (frame % 2 === 0) snapshot();
      schedule();
    } catch (error) {
      running = false;
      postMessage({type:"fatal", message:String(error?.stack || error)});
    }
  }, 50);
}
function respond(id, ok, data) { postMessage({type:"response", id, ok, data}); }

self.onmessage = async ({data}) => {
  const {id, type} = data;
  try {
    switch (type) {
      case "init":
        params = data.params;
        await init();
        world = new World(params.count, params.seed);
        applyParameters(params);
        frame = 0;
        snapshot();
        respond(id, true, {build: data.build});
        break;
      case "start":
        if (!running) { running = true; schedule(); }
        respond(id, true, {running});
        break;
      case "stop":
        running = false; clearTimeout(timer);
        respond(id, true, {running});
        break;
      case "reset":
        running = false; clearTimeout(timer);
        params = data.params;
        world = new World(params.count, params.seed);
        applyParameters(params);
        frame = 0; snapshot();
        respond(id, true, {running:false});
        break;
      case "controls":
        params = data.params; applyParameters(params);
        respond(id, true);
        break;
      case "step":
        running = false; clearTimeout(timer);
        world.step(data.steps || 10); frame += data.steps || 10;
        snapshot(); respond(id, true, {tick:world.tick()});
        break;
      case "replay":
        running = false; clearTimeout(timer);
        world = new World(params.count, params.seed); applyParameters(params);
        world.step(data.steps || 100); frame = data.steps || 100;
        snapshot(); respond(id, true, {tick:world.tick()});
        break;
      case "relations": {
        running = false; clearTimeout(timer);
        const created = world.form_relations(data.radius);
        snapshot(); respond(id, true, {created, total:world.relation_count()});
        break;
      }
      case "verify": {
        const ok = world.state_hash() === world.replay_hash();
        respond(id, true, {ok});
        break;
      }
      case "export-log":
        respond(id, true, world.export_event_log());
        break;
      case "export-manifest":
        respond(id, true, world.export_manifest(data.build));
        break;
      default:
        throw new Error("Unknown worker command: " + type);
    }
  } catch (error) {
    respond(id, false, String(error?.stack || error));
  }
};
