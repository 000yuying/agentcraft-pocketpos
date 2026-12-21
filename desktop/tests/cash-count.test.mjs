import test from 'node:test';
import assert from 'node:assert/strict';
import { countCash } from '../src/cashCount.ts';
test('面額合計包含紙鈔與硬幣，零清點是有效實點而非應有現金',()=>{
  assert.equal(countCash(['0','0','0','0','0','0','0']),0);
  assert.equal(countCash(['1','2','3','4','5','6','7']),2587);
});
test('拒絕不完整、負數、小數、空白及超出安全範圍',()=>{
  for(const value of ['', '-1','1.5',' 1','1e3','Infinity','9007199254740992']){
    assert.equal(countCash([value,'0','0','0','0','0','0']),null);
  }
  assert.equal(countCash([]),null);
  assert.equal(countCash(['9007199254740','0','0','0','0','0','992']),null);
});
