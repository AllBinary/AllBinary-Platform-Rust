//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.game.layer.special
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::collision::CollidableNeverCollideBehaviorFactory::CollidableNeverCollideBehaviorFactory;
use crate::org::allbinary::game::combat::damage::DamageableInterface::DamageableInterface;
use crate::org::allbinary::game::combat::destroy::DestroyableInterface::DestroyableInterface;
use crate::org::allbinary::game::combat::destroy::event::DestroyedEvent::DestroyedEvent;
use crate::org::allbinary::game::identification::BasicGroupFactory::BasicGroupFactory;
use crate::org::allbinary::game::identification::Group::Group;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayer;
use crate::org::allbinary::game::layer::pickup::PickedUpLayerInterfaceFactoryInterface::PickedUpLayerInterfaceFactoryInterface;
use crate::org::allbinary::game::layer::pickup::PickupBehavior::PickupBehavior;
use crate::org::allbinary::game::layer::pickup::PickupCompositeInterface::PickupCompositeInterface;
use crate::org::allbinary::game::part::PartInterface::PartInterface;
use crate::org::allbinary::game::part::PartInterfaceUtil::PartInterfaceUtil;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::RectangleFactory::RectangleFactory;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::math::PositionStrings::PositionStrings;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::view::ViewPositionBase::ViewPositionBase;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::SpecialGameInputInterface::SpecialGameInputInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CollidableDestroyableDamageableLayer {
    pub base: CollidableCompositeLayer,
    pub groupInterface: Vec<Option<Rc<RefCell<Group>>>>,
    pub readyForExplosion: bool,
    pub initWidth: i32,
    pub initHeight: i32,
    pub initX: i32,
    pub initY: i32,
    pub initZ: i32,
    pub partInterfaceArrayP: Vec<Option<Rc<RefCell<dyn PartInterface>>>>,
    pub pickupBehavior: Option<Rc<RefCell<PickupBehavior>>>,
    pub allBinaryGameLayerManagerP: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>,
    pub isDraggable: bool,
    pub isDragged: bool,
    pub isDropped: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CollidableDestroyableDamageableLayer
impl crate::java::lang::JavaCycles::JavaTrace for CollidableDestroyableDamageableLayer {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.groupInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.partInterfaceArrayP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.pickupBehavior, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.allBinaryGameLayerManagerP, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.groupInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.partInterfaceArrayP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.pickupBehavior);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.allBinaryGameLayerManagerP);
    }
}

pub static mut CollidableDestroyableDamageableLayer_NULL_COLLIDABLE_DESTROYABLE_DAMAGE_LAYER: std::cell::LazyCell<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = std::cell::LazyCell::new(|| ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone());
pub static CollidableDestroyableDamageableLayer_READYFOREXPLOSION: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("ReadyForExplosion: "));
impl DestroyableInterface for CollidableDestroyableDamageableLayer {
    fn isDestroyed(&mut self) -> bool { Self::isDestroyed(self) }
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for CollidableDestroyableDamageableLayer {
    fn getName(&mut self) -> String { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getName(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
}
impl DamageableInterface for CollidableDestroyableDamageableLayer {
    fn damage(&mut self, mut damage: i32, mut damageType: i32) { Self::damage(self, damage, damageType) }
    fn getDamage(&mut self, mut damageType: i32) -> i32 { Self::getDamage(self, damageType) }
}
impl PickupCompositeInterface for CollidableDestroyableDamageableLayer {
    fn getPickupBehavior(&mut self) -> Option<Rc<RefCell<PickupBehavior>>> { Self::getPickupBehavior(self) }
    fn setPickupBehavior(&mut self, mut pickupBehavior: Option<Rc<RefCell<PickupBehavior>>>) { Self::setPickupBehavior(self, pickupBehavior) }
}
impl SpecialGameInputInterface for CollidableDestroyableDamageableLayer {
    fn up(&mut self) { Self::up(self) }
    fn down(&mut self) { Self::down(self) }
    fn right(&mut self) { Self::right(self) }
    fn left(&mut self) { Self::left(self) }
    fn strafeLeft(&mut self) { Self::strafeLeft(self) }
    fn strafeRight(&mut self) { Self::strafeRight(self) }
    fn fire(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::fire(self, layerManager, gameKeyEvent) }
    fn special1(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::special1(self, layerManager, gameKeyEvent) }
    fn special2(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::special2(self, layerManager, gameKeyEvent) }
    fn special3(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::special3(self, layerManager, gameKeyEvent) }
    fn special4(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::special4(self, layerManager, gameKeyEvent) }
    fn special5(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::special5(self, layerManager, gameKeyEvent) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for CollidableDestroyableDamageableLayer {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::paintThreed(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self), p1) }
}
impl crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface for CollidableDestroyableDamageableLayer {
    fn getGroupInterface(&mut self) -> Vec<Option<Rc<RefCell<Group>>>> { Self::getGroupInterface(self) }
}
impl crate::org::allbinary::layer::LayerInterface::LayerInterface for CollidableDestroyableDamageableLayer {
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getHeight(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getWidth(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getHalfHeight(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getHalfHeight(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getHalfWidth(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getHalfWidth(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getXP(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getXP(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getYP(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getYP(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getZP(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getZP(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getX2(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getX2(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getY2(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getY2(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getZ2(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getZ2(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn isVisible(&mut self) -> bool { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::isVisible(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn moveDXYZ(&mut self, p1: i32, p2: i32, p3: i32) { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::moveDXYZ(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self), p1, p2, p3) }
    fn setVisible(&mut self, p1: bool) { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::setVisible(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self), p1) }
    fn implmentsTickableInterface(&mut self) -> bool { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::implmentsTickableInterface(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn implmentsCollidableInterface(&mut self) -> bool { crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayer::implmentsCollidableInterface(crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn::as_CollidableCompositeLayer_mut(self)) }
    fn implmentsGameInputInterface(&mut self) -> bool { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::implmentsGameInputInterface(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn implmentsArtificialIntelligenceCompositeInterface(&mut self) -> bool { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::implmentsArtificialIntelligenceCompositeInterface(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getType(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getType(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
}
impl crate::org::allbinary::layer::PositionInterface::PositionInterface for CollidableDestroyableDamageableLayer {
    fn setPosition(&mut self, p1: i32, p2: i32, p3: i32) { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::setPosition(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self), p1, p2, p3) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for CollidableDestroyableDamageableLayer {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayer::onEvent(crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn::as_AllBinaryGameLayer_mut(self), p1) }
}
impl crate::org::allbinary::view::event::ViewPositionEventListenerInterface::ViewPositionEventListenerInterface for CollidableDestroyableDamageableLayer {
    fn onChangeEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::view::event::ViewPositionEvent::ViewPositionEvent>>>) { crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayer::onChangeEvent(crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn::as_AllBinaryGameLayer_mut(self), p1) }
}

impl CollidableDestroyableDamageableLayer {
    

    pub fn getNullInstance() -> Option<Rc<RefCell<dyn CollidableDestroyableDamageableLayerDyn>>> {
        if match (&unsafe { CollidableDestroyableDamageableLayer_NULL_COLLIDABLE_DESTROYABLE_DAMAGE_LAYER.clone() }, &({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            unsafe { *CollidableDestroyableDamageableLayer_NULL_COLLIDABLE_DESTROYABLE_DAMAGE_LAYER = crate::java::lang::JavaSelf::java_box_reference(CollidableDestroyableDamageableLayer::new({ let java_argument = ({ let java_field = jcall!(BasicGroupFactory::getInstance()).NONE_ARRAY.clone(); java_field }).clone(); java_argument }, { let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, crate::org::allbinary::graphics::RectangleFactory::RectangleFactory_SINGLETON.with(Clone::clone).clone(), crate::org::allbinary::view::ViewPositionBase::ViewPositionBase_NULL_VIEW_POSITION.with(Clone::clone).clone())) };
        }
        return { let erased = (unsafe { CollidableDestroyableDamageableLayer_NULL_COLLIDABLE_DESTROYABLE_DAMAGE_LAYER.clone() }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn CollidableDestroyableDamageableLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn CollidableDestroyableDamageableLayerDyn>>) }) };
    }
    

    pub fn new_struct(mut groupInterface: Vec<Option<Rc<RefCell<Group>>>>, mut name: String, mut layerInfo: Option<Rc<RefCell<Rectangle>>>, mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(groupInterface, name, layerInfo, viewPosition);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut groupInterface: Vec<Option<Rc<RefCell<Group>>>>, mut name: String, mut layerInfo: Option<Rc<RefCell<Rectangle>>>, mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(name.clone(), layerInfo.clone(), viewPosition.clone(), { let java_argument = CollidableNeverCollideBehaviorFactory::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::collision::CollidableBaseBehaviorFactory::CollidableBaseBehaviorFactoryDyn>>); java_argument });
        this.partInterfaceArrayP = PartInterfaceUtil::getZeroArray();
        this.allBinaryGameLayerManagerP = AllBinaryGameLayerManager::getNullInstance();
        this.isDraggable = false;
        this.isDragged = false;
        this.isDropped = false;
        // super(...) is in the struct literal above
        this.initWidth = { let java_value = (jcall!(layerInfo).getWidth()).clone(); java_value };
        this.initHeight = { let java_value = (jcall!(layerInfo).getHeight()).clone(); java_value };
        this.groupInterface = groupInterface.clone();
        this.pickupBehavior = { let java_value = (PickupBehavior::getNullInstance()).clone(); java_value };
    }

    pub fn new(mut groupInterface: Vec<Option<Rc<RefCell<Group>>>>, mut name: String, mut layerInfo: Option<Rc<RefCell<Rectangle>>>, mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(groupInterface, name, layerInfo, viewPosition);
        this
    }
    

    // throws Exception
    pub fn initPosition(&mut self) {
        { let java_arguments = (self.initX.clone(), self.initY.clone(), self.initZ.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::setPosition(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    // throws Exception
    pub fn initPositionXYZ(&mut self, mut x: i32, mut y: i32, mut z: i32) {
        self.initX = x.clone();
        self.initY = y.clone();
        self.initZ = z.clone();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_arguments = (graphics.clone(),); self.base.paint(java_arguments.0) };
    }
    

    // throws Exception
    pub fn damage(&mut self, mut damage: i32, mut damageType: i32) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn getDamage(&mut self, mut damageType: i32) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn isDestroyed(&mut self) -> bool {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    pub fn getGroupInterface(&mut self) -> Vec<Option<Rc<RefCell<Group>>>> {
        return self.groupInterface.clone();
    }
    

    pub fn setGroupInterface(&mut self, mut teamInterface: Vec<Option<Rc<RefCell<Group>>>>) {
        self.groupInterface = teamInterface.clone();
    }
    

    // throws Exception
    pub fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) {
        self.allBinaryGameLayerManagerP = allBinaryGameLayerManager.clone();
        if crate::java::lang::JavaSelf::java_is_null(&(self.allBinaryGameLayerManagerP)) {
            panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
        }
    }
    

    pub fn isReadyForExplosion(&mut self) -> bool {
        return self.readyForExplosion.clone();
    }
    

    pub fn setReadyForExplosion(&mut self, mut isReadyForExplosion: bool) {
        self.readyForExplosion = isReadyForExplosion.clone();
    }
    

    pub fn getInitWidth(&mut self) -> i32 {
        return self.initWidth.clone();
    }
    

    pub fn getInitHeight(&mut self) -> i32 {
        return self.initHeight.clone();
    }
    

    pub fn getInitX(&mut self) -> i32 {
        return self.initX.clone();
    }
    

    pub fn getInitY(&mut self) -> i32 {
        return self.initY.clone();
    }
    

    // throws Exception
    pub fn up(&mut self) {
    }
    

    // throws Exception
    pub fn down(&mut self) {
    }
    

    // throws Exception
    pub fn right(&mut self) {
    }
    

    // throws Exception
    pub fn left(&mut self) {
    }
    

    // throws Exception
    pub fn strafeLeft(&mut self) {
    }
    

    // throws Exception
    pub fn strafeRight(&mut self) {
    }
    

    // throws Exception
    pub fn fire(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
    }
    

    // throws Exception
    pub fn special1(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
    }
    

    // throws Exception
    pub fn special2(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
    }
    

    // throws Exception
    pub fn special3(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
    }
    

    // throws Exception
    pub fn special4(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
    }
    

    // throws Exception
    pub fn special5(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
    }
    

    // throws Exception
    pub fn upAnalog(&mut self, mut yAnalogValue: i32) {
    }
    

    // throws Exception
    pub fn downAnalog(&mut self, mut yAnalogValue: i32) {
    }
    

    // throws Exception
    pub fn rightAnalog(&mut self, mut xAnalogValue: i32) {
    }
    

    // throws Exception
    pub fn leftAnalog(&mut self, mut xAnalogValue: i32) {
    }
    

    // throws Exception
    pub fn rightTrigger(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>, mut xAnalogValue: i32) {
    }
    

    // throws Exception
    pub fn leftTrigger(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>, mut xAnalogValue: i32) {
    }
    

    pub fn onDestroyed(&mut self, mut destroyedEvent: Option<Rc<RefCell<DestroyedEvent>>>) {
    }
    

    pub fn getPickupBehavior(&mut self) -> Option<Rc<RefCell<PickupBehavior>>> {
        return self.pickupBehavior.clone();
    }
    

    pub fn setPickupBehavior(&mut self, mut pickupBehavior: Option<Rc<RefCell<PickupBehavior>>>) {
        self.pickupBehavior = pickupBehavior.clone();
    }
    

    // throws Exception
    pub fn addPart(&mut self, mut pickedUpLayerInterfaceFactoryInterface: Option<Rc<RefCell<dyn PickedUpLayerInterfaceFactoryInterface>>>) {
    }
    

    pub fn setPartInterfaceArray(&mut self, mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>>) {
        self.partInterfaceArrayP = partInterfaceArray.clone();
    }
    

    pub fn getPartInterfaceArray(&mut self) -> Vec<Option<Rc<RefCell<dyn PartInterface>>>> {
        return self.partInterfaceArrayP.clone();
    }
    

    pub fn toStringAppend(&mut self, mut stringBuffer: Option<Rc<RefCell<StringMaker>>>) {
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        let mut positionStrings: Option<Rc<RefCell<PositionStrings>>> = PositionStrings::getInstance();
        { let java_arguments = (stringBuffer.clone(),); self.base.toStringAppend(java_arguments.0) };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).NEW_LINE.clone(); java_field }).clone());
        let mut groupInterfaceArray: Vec<Option<Rc<RefCell<Group>>>> = { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getGroupInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut size: i32 = (groupInterfaceArray.len() as i32).clone();
        for index in (0..size) {
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(groupInterfaceArray[(index) as usize]).toString(); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).COMMA.clone(); java_field }).clone());
        }
        let mut pickupBehavior: Option<Rc<RefCell<PickupBehavior>>> = { let java_arguments = (); <dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>::getPickupBehavior(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        if !crate::java::lang::JavaSelf::java_is_null(&(pickupBehavior)) {
            jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).NEW_LINE.clone(); java_field }).clone());
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(pickupBehavior).toString(); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        }
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).NEW_LINE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(CollidableDestroyableDamageableLayer_READYFOREXPLOSION.with(Clone::clone).clone());
        jcall!(stringBuffer).appendboolean(self.readyForExplosion.clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).NEW_LINE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).X_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(self.initX.clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).Y_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(self.initX.clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).Z_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(self.initZ.clone());
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        { let java_arguments = (stringBuffer.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::toStringAppend(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        return jcall!(stringBuffer).toString();
    }
    

    // throws Exception
    pub fn fireOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn CollidableDestroyableDamageableLayerDyn>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn DestroyableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn DestroyableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn DamageableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn DamageableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn PickupCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PickupCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn SpecialGameInputInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn SpecialGameInputInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::LayerInterface::LayerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::LayerInterface::LayerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::PositionInterface::PositionInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::PositionInterface::PositionInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::view::event::ViewPositionEventListenerInterface::ViewPositionEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::view::event::ViewPositionEventListenerInterface::ViewPositionEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::collision::CollidableInterfaceCompositeInterface::CollidableInterfaceCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::collision::CollidableInterfaceCompositeInterface::CollidableInterfaceCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::destroy::DestroyableInterface::DestroyableInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::damage::DamageableInterface::DamageableInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::special::SpecialGameInputInterface::SpecialGameInputInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CollidableDestroyableDamageableLayer CollidableCompositeLayer AllBinaryGameLayer AllBinaryLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " CollidableDestroyableDamageableLayer CollidableCompositeLayer AllBinaryGameLayer AllBinaryLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " CollidableDestroyableDamageableLayer CollidableCompositeLayer AllBinaryGameLayer AllBinaryLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " CollidableDestroyableDamageableLayer CollidableCompositeLayer AllBinaryGameLayer AllBinaryLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " CollidableDestroyableDamageableLayer CollidableCompositeLayer AllBinaryGameLayer AllBinaryLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: CollidableCompositeLayer::default_struct(),
            groupInterface: Vec::new(),
            readyForExplosion: false,
            initWidth: 0,
            initHeight: 0,
            initX: 0,
            initY: 0,
            initZ: 0,
            partInterfaceArrayP: Vec::new(),
            pickupBehavior: None,
            allBinaryGameLayerManagerP: None,
            isDraggable: false,
            isDragged: false,
            isDropped: false,
        }
    }
}
impl std::ops::Deref for CollidableDestroyableDamageableLayer {
    type Target = CollidableCompositeLayer;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CollidableDestroyableDamageableLayer {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait CollidableDestroyableDamageableLayerDyn: crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn + crate::org::allbinary::game::layer::pickup::PickupCompositeInterface::PickupCompositeInterface {
    fn as_CollidableDestroyableDamageableLayer(&self) -> &CollidableDestroyableDamageableLayer;
    fn as_CollidableDestroyableDamageableLayer_mut(&mut self) -> &mut CollidableDestroyableDamageableLayer;
    fn initPosition(&mut self) { CollidableDestroyableDamageableLayer::initPosition(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn initPositionXYZ(&mut self, mut x: i32, mut y: i32, mut z: i32) { CollidableDestroyableDamageableLayer::initPositionXYZ(self.as_CollidableDestroyableDamageableLayer_mut(), x, y, z) }
    fn damage(&mut self, mut damage: i32, mut damageType: i32) { CollidableDestroyableDamageableLayer::damage(self.as_CollidableDestroyableDamageableLayer_mut(), damage, damageType) }
    fn getDamage(&mut self, mut damageType: i32) -> i32 { CollidableDestroyableDamageableLayer::getDamage(self.as_CollidableDestroyableDamageableLayer_mut(), damageType) }
    fn isDestroyed(&mut self) -> bool { CollidableDestroyableDamageableLayer::isDestroyed(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn setGroupInterface(&mut self, mut teamInterface: Vec<Option<Rc<RefCell<Group>>>>) { CollidableDestroyableDamageableLayer::setGroupInterface(self.as_CollidableDestroyableDamageableLayer_mut(), teamInterface) }
    fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) { CollidableDestroyableDamageableLayer::setAllBinaryGameLayerManager(self.as_CollidableDestroyableDamageableLayer_mut(), allBinaryGameLayerManager) }
    fn isReadyForExplosion(&mut self) -> bool { CollidableDestroyableDamageableLayer::isReadyForExplosion(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn setReadyForExplosion(&mut self, mut isReadyForExplosion: bool) { CollidableDestroyableDamageableLayer::setReadyForExplosion(self.as_CollidableDestroyableDamageableLayer_mut(), isReadyForExplosion) }
    fn getInitWidth(&mut self) -> i32 { CollidableDestroyableDamageableLayer::getInitWidth(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn getInitHeight(&mut self) -> i32 { CollidableDestroyableDamageableLayer::getInitHeight(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn getInitX(&mut self) -> i32 { CollidableDestroyableDamageableLayer::getInitX(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn getInitY(&mut self) -> i32 { CollidableDestroyableDamageableLayer::getInitY(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn up(&mut self) { CollidableDestroyableDamageableLayer::up(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn down(&mut self) { CollidableDestroyableDamageableLayer::down(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn right(&mut self) { CollidableDestroyableDamageableLayer::right(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn left(&mut self) { CollidableDestroyableDamageableLayer::left(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn strafeLeft(&mut self) { CollidableDestroyableDamageableLayer::strafeLeft(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn strafeRight(&mut self) { CollidableDestroyableDamageableLayer::strafeRight(self.as_CollidableDestroyableDamageableLayer_mut()) }
    fn fireOnReferenceFn(&self) -> fn(address: usize, p1: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, p2: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) -> () { |address, p1, p2| crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer::fireOnReference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(address), p1, p2) }
    fn fire(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { CollidableDestroyableDamageableLayer::fire(self.as_CollidableDestroyableDamageableLayer_mut(), layerManager, gameKeyEvent) }
    fn special1(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { CollidableDestroyableDamageableLayer::special1(self.as_CollidableDestroyableDamageableLayer_mut(), layerManager, gameKeyEvent) }
    fn special2(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { CollidableDestroyableDamageableLayer::special2(self.as_CollidableDestroyableDamageableLayer_mut(), layerManager, gameKeyEvent) }
    fn special3(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { CollidableDestroyableDamageableLayer::special3(self.as_CollidableDestroyableDamageableLayer_mut(), layerManager, gameKeyEvent) }
    fn special4(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { CollidableDestroyableDamageableLayer::special4(self.as_CollidableDestroyableDamageableLayer_mut(), layerManager, gameKeyEvent) }
    fn special5(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { CollidableDestroyableDamageableLayer::special5(self.as_CollidableDestroyableDamageableLayer_mut(), layerManager, gameKeyEvent) }
    fn upAnalog(&mut self, mut yAnalogValue: i32) { CollidableDestroyableDamageableLayer::upAnalog(self.as_CollidableDestroyableDamageableLayer_mut(), yAnalogValue) }
    fn downAnalog(&mut self, mut yAnalogValue: i32) { CollidableDestroyableDamageableLayer::downAnalog(self.as_CollidableDestroyableDamageableLayer_mut(), yAnalogValue) }
    fn rightAnalog(&mut self, mut xAnalogValue: i32) { CollidableDestroyableDamageableLayer::rightAnalog(self.as_CollidableDestroyableDamageableLayer_mut(), xAnalogValue) }
    fn leftAnalog(&mut self, mut xAnalogValue: i32) { CollidableDestroyableDamageableLayer::leftAnalog(self.as_CollidableDestroyableDamageableLayer_mut(), xAnalogValue) }
    fn rightTrigger(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>, mut xAnalogValue: i32) { CollidableDestroyableDamageableLayer::rightTrigger(self.as_CollidableDestroyableDamageableLayer_mut(), layerManager, gameKeyEvent, xAnalogValue) }
    fn leftTrigger(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>, mut xAnalogValue: i32) { CollidableDestroyableDamageableLayer::leftTrigger(self.as_CollidableDestroyableDamageableLayer_mut(), layerManager, gameKeyEvent, xAnalogValue) }
    fn onDestroyed(&mut self, mut destroyedEvent: Option<Rc<RefCell<DestroyedEvent>>>) { CollidableDestroyableDamageableLayer::onDestroyed(self.as_CollidableDestroyableDamageableLayer_mut(), destroyedEvent) }
    fn addPart(&mut self, mut pickedUpLayerInterfaceFactoryInterface: Option<Rc<RefCell<dyn PickedUpLayerInterfaceFactoryInterface>>>) { CollidableDestroyableDamageableLayer::addPart(self.as_CollidableDestroyableDamageableLayer_mut(), pickedUpLayerInterfaceFactoryInterface) }
    fn setPartInterfaceArray(&mut self, mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>>) { CollidableDestroyableDamageableLayer::setPartInterfaceArray(self.as_CollidableDestroyableDamageableLayer_mut(), partInterfaceArray) }
    fn getPartInterfaceArray(&mut self) -> Vec<Option<Rc<RefCell<dyn PartInterface>>>> { CollidableDestroyableDamageableLayer::getPartInterfaceArray(self.as_CollidableDestroyableDamageableLayer_mut()) }
}
impl CollidableDestroyableDamageableLayerDyn for CollidableDestroyableDamageableLayer {
    fn as_CollidableDestroyableDamageableLayer(&self) -> &CollidableDestroyableDamageableLayer { self }
    fn as_CollidableDestroyableDamageableLayer_mut(&mut self) -> &mut CollidableDestroyableDamageableLayer { self }
}

impl crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn for CollidableDestroyableDamageableLayer {
    fn as_CollidableCompositeLayer(&self) -> &crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayer { &self.base }
    fn as_CollidableCompositeLayer_mut(&mut self) -> &mut crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayer { &mut self.base }
}
impl crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn for CollidableDestroyableDamageableLayer {
    fn as_AllBinaryGameLayer(&self) -> &crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayer { &self.base.base }
    fn as_AllBinaryGameLayer_mut(&mut self) -> &mut crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayer { &mut self.base.base }
}
impl crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn for CollidableDestroyableDamageableLayer {
    fn as_AllBinaryLayer(&self) -> &crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer { &self.base.base.base }
    fn as_AllBinaryLayer_mut(&mut self) -> &mut crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer { &mut self.base.base.base }
    fn onChangeEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::view::event::ViewPositionEvent::ViewPositionEvent>>>) { crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayer::onChangeEvent(crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn::as_AllBinaryGameLayer_mut(self), p1) }
    fn getGroupInterface(&mut self) -> Vec<Option<Rc<RefCell<Group>>>> { Self::getGroupInterface(self) }
    fn implmentsCollidableInterface(&mut self) -> bool { crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayer::implmentsCollidableInterface(crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn::as_CollidableCompositeLayer_mut(self)) }
    fn toString(&mut self) -> String { Self::toString(self) }
}
impl crate::org::allbinary::layer::Layer::LayerDyn for CollidableDestroyableDamageableLayer {
    fn as_Layer(&self) -> &crate::org::allbinary::layer::Layer::Layer { &self.base.base.base.base }
    fn as_Layer_mut(&mut self) -> &mut crate::org::allbinary::layer::Layer::Layer { &mut self.base.base.base.base }
    fn setPosition(&mut self, p1: i32, p2: i32, p3: i32) { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::setPosition(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self), p1, p2, p3) }
    fn moveDXYZ(&mut self, p1: i32, p2: i32, p3: i32) { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::moveDXYZ(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self), p1, p2, p3) }
    fn getXP(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getXP(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getYP(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getYP(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getZP(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getZP(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getWidth(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn getHeight(&mut self) -> i32 { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::getHeight(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn setVisible(&mut self, p1: bool) { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::setVisible(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self), p1) }
    fn isVisible(&mut self) -> bool { crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::isVisible(crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::as_AllBinaryLayer_mut(self)) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn toStringAppend(&mut self, mut stringBuffer: Option<Rc<RefCell<StringMaker>>>) { Self::toStringAppend(self, stringBuffer) }
}
impl crate::org::allbinary::game::collision::CollidableInterfaceCompositeInterface::CollidableInterfaceCompositeInterface for CollidableDestroyableDamageableLayer {
    fn getCollidableInferface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::collision::CollidableBaseBehavior::CollidableBaseBehaviorDyn>>> { crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayer::getCollidableInferface(crate::org::allbinary::game::layer::CollidableCompositeLayer::CollidableCompositeLayerDyn::as_CollidableCompositeLayer_mut(self)) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for CollidableDestroyableDamageableLayer {
    fn set(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::khronos::opengles::GL::GL>>>) { crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayer::set(crate::org::allbinary::game::layer::AllBinaryGameLayer::AllBinaryGameLayerDyn::as_AllBinaryGameLayer_mut(self), p1) }
}


