import { chromium } from "playwright";
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
const root=process.cwd();
const mime={".html":"text/html",".js":"text/javascript",".css":"text/css"};
const server=http.createServer((req,res)=>{const file=path.join(root,decodeURIComponent(new URL(req.url,"http://localhost").pathname));if(!file.startsWith(root)){res.writeHead(403).end();return}try{res.setHeader("content-type",mime[path.extname(file)]||"application/octet-stream");res.end(fs.readFileSync(file))}catch{res.writeHead(404).end("not found")}});
await new Promise(r=>server.listen(4174,"127.0.0.1",r));
const browser=await chromium.launch({headless:true});
try{
 const page=await browser.newPage({viewport:{width:1280,height:800}});
 const errors=[];page.on("pageerror",e=>errors.push(e.message));
 await page.goto("http://127.0.0.1:4174/field.html",{waitUntil:"networkidle"});
 await page.waitForFunction(()=>!!window.MeatwareField);
 const deterministic=await page.evaluate(()=>{
  const sim=window.MeatwareField;document.getElementById("seed").value="27182";sim.reset();
  for(let i=0;i<8;i++)sim.step();const first=sim.snapshot();
  sim.reset();for(let i=0;i<8;i++)sim.step();const second=sim.snapshot();
  sim.load(JSON.parse(first));return first===second&&sim.snapshot()===first;
 });
 if(!deterministic)throw new Error("Field seeded replay/checkpoint round-trip failed");
 await page.locator("#coupling").evaluate(el=>{el.value="0.12";el.dispatchEvent(new Event("input",{bubbles:true}))});
 if((await page.locator("#couplingOut").textContent()).trim()!=="0.12")throw new Error("Substrate coupling control did not update");
 if(errors.length)throw new Error("Browser errors: "+errors.join("; "));
 console.log("Field browser smoke passed: seeded replay, all-field checkpoint round-trip, coupling control.");
}finally{await browser.close();server.close()}
