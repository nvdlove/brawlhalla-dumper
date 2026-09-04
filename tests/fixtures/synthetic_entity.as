// Synthetic fixture class. This is NOT a current Brawlhalla binary.
// It exists only to prove AS3/ABC parser agreement, including the
// implements-interface list.
package {
    public class SyntheticEntity extends Object implements IDamageable, IEntity {
        public var entityID:uint;
        public var damage:Number;
        public var owner:Object;
        public var enabled:Boolean;
        public var target:SyntheticEntity;
    }
}
