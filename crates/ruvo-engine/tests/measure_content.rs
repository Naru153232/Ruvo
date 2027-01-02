//! 一覧の内側の計測が、子の占める大きさも知らせることを確認する。

mod common;

use common::App;

/// `content` の計測だけに `contentHeight` が付き、CSS で決まった高さと中身の高さを区別できる。
#[test]
fn content_measures_report_the_children_size() {
	// 通知の値を、印の四角形の幅(内側の高さ)と高さ(子の高さ)にする。
	let code = "globalThis.__ruvo.commit([['create',1,'view'],['root',1],\
		['create',5,'view'],['insert',1,5,null],['create',8,'view'],['insert',1,8,null],\
		['create',2,'view'],['insert',1,2,null],['prop',2,'data-ruvo-measure','content'],\
		['prop',2,'style','flex:none;width:40px;height:100px;overflow:auto;padding:5px'],\
		['create',3,'view'],['insert',2,3,null],['prop',3,'style','flex:none;height:60px'],\
		['create',4,'view'],['insert',2,4,null],['prop',4,'style','flex:none;height:90px'],\
		['create',6,'view'],['insert',1,6,null],['prop',6,'data-ruvo-measure','content'],\
		['prop',6,'style','flex:none;width:40px'],\
		['create',7,'view'],['insert',6,7,null],['prop',7,'style','flex:none;height:70px']]);\
		globalThis.__ruvo.onEvent((id,type,event)=>{ if(type==='measure') globalThis.__ruvo.commit(\
		[['prop',id===2?5:8,'style','flex:none;background:red;width:'+event.height+'px;height:'\
		+event.contentHeight+'px']]); });";
	let mut app = App::new();

	app.update(vec![common::module("src/App.tsx", code)], "");
	app.engine.frame();

	let sizes: Vec<_> = app
		.boxes()
		.iter()
		.map(|&[_, _, width, height]| (width, height))
		.collect();

	// 高さを指定した入れ物は内側 90、子 150。指定のない入れ物は、二つが同じになる。
	assert_eq!(sizes, [(90.0, 150.0), (70.0, 70.0)]);
}
