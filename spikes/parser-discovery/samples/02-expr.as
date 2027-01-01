package {
    public class Expr {
        public function run(x:*, arr:Array, o:Object):void {
            var a:Boolean = x is Foo;
            var b:Foo = x as Foo;
            var v:Vector.<int> = new Vector.<int>();
            var u:uint = uint(x);
            for each (var y:* in arr) { trace(y); }
            for (var k:String in o) { trace(k); }
            var f:Function = function(...rest):void {};
        }
    }
}
