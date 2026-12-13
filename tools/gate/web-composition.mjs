// O compilador TypeScript já faz parte do checkout local do Coss.
// Só usamos o parser, sem executar o componente ou resolver a aplicação.
import { createRequire } from 'node:module';
import { join } from 'node:path';
import { readFileSync } from 'node:fs';

export function webReader(root) {
  const require = createRequire(import.meta.url);
  let ts;
  try { ts = require(join(root, 'node_modules/typescript/lib/typescript.js')); }
  catch (e) { throw Error('TypeScript do Coss ausente. Em target/coss-src execute bun install --frozen-lockfile.', { cause: e }); }
  if (ts.version !== '5.9.3') throw Error('Confira a versão do TypeScript no bun.lock do Coss: ' + ts.version);
  return function read(file, source = readFileSync(join(root, file), 'utf8'), scope) {
    const ast = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    if (ast.parseDiagnostics.length) throw Error(file + ': ' + ast.parseDiagnostics[0].messageText);
    const names = new Map(), namespaces = new Map(), result = [];
    const helpers = new Map(), arrays = new Map(), exported = new Set();
    let entry;
    for (const stmt of ast.statements) {
      if (ts.isExportDeclaration(stmt) && stmt.exportClause && ts.isNamedExports(stmt.exportClause)) {
        for (const spec of stmt.exportClause.elements) exported.add(spec.propertyName?.text ?? spec.name.text);
      }
      if (ts.isExportAssignment(stmt)) entry = stmt.expression;
      if (ts.isFunctionDeclaration(stmt)) {
        if (stmt.name) helpers.set(stmt.name.text, stmt);
        if (stmt.modifiers?.some(m => m.kind === ts.SyntaxKind.DefaultKeyword)) entry = stmt;
      }
      if (ts.isVariableStatement(stmt)) for (const decl of stmt.declarationList.declarations) {
        if (decl.initializer && ts.isArrowFunction(decl.initializer)) helpers.set(decl.name.getText(ast), decl.initializer);
      }
      if (!ts.isImportDeclaration(stmt) || stmt.importClause?.isTypeOnly) continue;
      const path = stmt.moduleSpecifier.text;
      const group = stmt.importClause?.namedBindings;
      if (!group || !/(?:\/registry\/default\/(?:ui|chat)\/|\/components\/ui\/|^\.\/)/.test(path)) continue;
      if (ts.isNamespaceImport(group)) {
        namespaces.set(group.name.text, path.split('/').pop());
        continue;
      }
      for (const spec of group.elements) {
        if (!spec.isTypeOnly) names.set(spec.name.text, {
          type: spec.propertyName?.text ?? spec.name.text,
          module: path.split('/').pop(),
        });
      }
    }
    function resolve(tag) {
      if (ts.isPropertyAccessExpression(tag)) {
        const module = namespaces.get(tag.expression.getText(ast));
        if (module) return { type: tag.name.text, module };
      }
      return names.get(tag.getText(ast));
    }
    function arrayLength(node) {
      if (ts.isParenthesizedExpression(node) || ts.isAsExpression(node)) return arrayLength(node.expression);
      if (ts.isIdentifier(node)) return arrays.get(node.text);
      if (ts.isArrayLiteralExpression(node) && node.elements.every(e => !ts.isSpreadElement(e))) return node.elements.length;
    }
    const mobile = new Set();
    const stack = new Set();
    function visit(node, parents = [], times = 1) {
      if (ts.isVariableDeclaration(node) && node.initializer) {
        const n = arrayLength(node.initializer);
        if (n != null) arrays.set(node.name.getText(ast), n);
      }
      if (ts.isBlock(node)) {
        // Os auxiliares locais só entram pelas chamadas da função em uso.
        const previous = new Map(helpers);
        const sizes = new Map(arrays);
        const definitions = new Set();
        for (const stmt of node.statements) {
          if (ts.isFunctionDeclaration(stmt) && stmt.name) {
            helpers.set(stmt.name.text, stmt);
            definitions.add(stmt);
          }
          if (ts.isVariableStatement(stmt) && stmt.declarationList.declarations.length === 1) {
            const d = stmt.declarationList.declarations[0];
            if (d.initializer && (ts.isArrowFunction(d.initializer) || ts.isFunctionExpression(d.initializer))) {
              helpers.set(d.name.getText(ast), d.initializer);
              definitions.add(stmt);
            }
          }
        }
        for (const stmt of node.statements) {
          if (!definitions.has(stmt)) visit(stmt, parents, times);
          if (ts.isReturnStatement(stmt)) break;
        }
        helpers.clear();
        arrays.clear();
        for (const [k, v] of previous) helpers.set(k, v);
        for (const [k, v] of sizes) arrays.set(k, v);
        return;
      }
      if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression)
          && node.expression.name.text === 'map' && node.arguments.length) {
        const count = arrayLength(node.expression.expression);
        if (count != null) {
          const cb = node.arguments[0];
          const callback = helpers.get(cb.getText(ast)) ?? cb;
          if (count && !stack.has(callback)) {
            stack.add(callback);
            visit(callback, parents, times * count);
            stack.delete(callback);
          }
          return;
        }
      }
      if (ts.isVariableDeclaration(node) && node.initializer && ts.isCallExpression(node.initializer)
          && node.initializer.expression.getText(ast) === 'useMediaQuery'
          && node.initializer.arguments[0]?.text === 'max-md') mobile.add(node.name.getText(ast));
      // A documentação é desktop. O fluxo após o retorno mobile é o que renderiza.
      if (ts.isIfStatement(node) && mobile.has(node.expression.getText(ast))) {
        if (node.elseStatement) visit(node.elseStatement, parents, times);
        return;
      }
      // A Toolbar ainda não porta o Select de fonte com seu Tooltip.
      if (file.endsWith('/p-toolbar-1.tsx') && ts.isJsxElement(node)
          && resolve(node.openingElement.tagName)?.type === 'Select') return;
      // Um elemento fechado em si mesmo não tem filhos. Ícones irmãos
      // nunca pertencem ao botão. Inclua também JSX em props como render.
      const tag = ts.isJsxElement(node) ? node.openingElement : ts.isJsxSelfClosingElement(node) ? node : null;
      const helper = tag?.tagName ?? (ts.isCallExpression(node) ? node.expression : null);
      if (helper && ts.isIdentifier(helper) && helpers.has(helper.text) && !stack.has(helper.text)) {
        stack.add(helper.text);
        visit(helpers.get(helper.text), parents, times);
        stack.delete(helper.text);
      }
      if (tag) {
        const piece = resolve(tag.tagName);
        if (piece) {
          const props = {};
          for (const attr of tag.attributes.properties) {
            if (ts.isJsxAttribute(attr) && attr.initializer && ts.isStringLiteral(attr.initializer)) {
              props[attr.name.getText(ast)] = attr.initializer.text;
            }
          }
          const icons = (node.children ?? []).filter(c => ts.isJsxSelfClosingElement(c))
            .map(c => c.tagName.getText(ast)).filter(s => s.endsWith('Icon'));
          result.push({ ...piece, props, times, parents, icon: icons.length === 1 ? icons[0].slice(0, -4) : undefined,
            line: ast.getLineAndCharacterOfPosition(node.getStart(ast)).line + 1 });
          parents = [...parents, piece.type];
        }
      }
      ts.forEachChild(node, child => visit(child, parents, times));
    }
    if (scope) {
      if (!helpers.has(scope)) throw Error(file + ' sem a função ' + scope);
      visit(helpers.get(scope));
    } else if (entry) {
      for (const stmt of ast.statements) {
        if (!ts.isVariableStatement(stmt)) continue;
        for (const decl of stmt.declarationList.declarations) {
          if (!decl.initializer) continue;
          const n = arrayLength(decl.initializer);
          if (n != null) arrays.set(decl.name.getText(ast), n);
        }
      }
      visit(helpers.get(entry.getText(ast)) ?? entry);
    } else {
      // Módulos com várias exportações (UI e chat) ou trecho avulso do MDX.
      for (const stmt of ast.statements) {
        if (ts.isFunctionDeclaration(stmt) && !exported.has(stmt.name?.text)
            && !stmt.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)) continue;
        visit(stmt);
      }
    }
    return result;
  };
}
