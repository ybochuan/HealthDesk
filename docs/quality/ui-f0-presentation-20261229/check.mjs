import {project} from "./projection.mjs";
import {readFileSync} from "node:fs";
function run(project,cases){let passed=0, fail=[];for(const c of cases){try{const actual=project(c.input);const mismatches=Object.keys(c.expect).filter(k=>JSON.stringify(actual[k])!==JSON.stringify(c.expect[k]));if(mismatches.length){fail.push({name:c.name,keys:mismatches});}else passed++;}catch(e){fail.push({name:c.name,error:String(e)})}}return {passed,total:cases.length,fail};}
const cases=JSON.parse(readFileSync(new URL("./cases.json",import.meta.url),"utf8"));
const result=run(process.argv.includes("--stub")?()=>({}):project,cases);
console.log(JSON.stringify(result,null,2));
if(result.fail.length) process.exitCode=1;
