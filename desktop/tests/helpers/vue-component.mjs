import { readFile } from 'node:fs/promises';
import { parse, compileScript } from '@vue/compiler-sfc';
import ts from 'typescript';
export async function component(path) {
  const { descriptor } = parse(await readFile(new URL(`../../src/components/${path}.vue`, import.meta.url), 'utf8'));
  const compiled = compileScript(descriptor, { id: path, inlineTemplate: true });
  let code = ts.transpileModule(compiled.content, { compilerOptions: { module: ts.ModuleKind.ESNext } }).outputText;
  for (const name of ['vue', '@lucide/vue']) code = code.replaceAll(`from "${name}"`, `from ${JSON.stringify(import.meta.resolve(name))}`).replaceAll(`from '${name}'`, `from ${JSON.stringify(import.meta.resolve(name))}`);
  for (const match of [...code.matchAll(/from ['"]\.\/(Ui\w+)\.vue['"]/g)]) {
    code = code.replace(match[0], `from ${JSON.stringify(await component(`ui/${match[1]}`))}`);
  }
  return 'data:text/javascript;base64,' + Buffer.from(code).toString('base64');
}
