package com.example {
    import com.foo.Bar;
    import flexon.core.*;

    [Bindable]
    public class UserService extends Bar implements IFoo {
        private var _x:String;
        public var name:String = "a";
        private static const PORT:uint = 6969;

        public function UserService() {
            super();
            trace("hi");
        }

        override public function foo():void {}
        private function _init():void {}
        public function get x():String { return _x; }
        public function set x(v:String):void { _x = v; }
    }
}
