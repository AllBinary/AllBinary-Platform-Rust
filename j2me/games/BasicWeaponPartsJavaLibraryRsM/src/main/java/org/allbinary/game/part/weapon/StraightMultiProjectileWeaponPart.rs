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
// package org.allbinary.game.part.weapon
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::game::combat::weapon::WeaponProperties::WeaponProperties;
use crate::org::allbinary::game::layer::weapon::WeaponLayer::WeaponLayer;
use crate::org::allbinary::game::layer::weapon::WeaponLayerCircularPool::WeaponLayerCircularPool;
use crate::org::allbinary::game::score::NoScoreable::NoScoreable;
use crate::org::allbinary::game::score::ScoreableInterface::ScoreableInterface;
use crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::math::NoDecimalTrigTable::NoDecimalTrigTable;
use crate::java::lang::Exception::*;
use super::BasicWeaponPart::BasicWeaponPart;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct StraightMultiProjectileWeaponPart {
    pub base: BasicWeaponPart,
    pub weaponLayerCircularStaticPool: Option<Rc<RefCell<WeaponLayerCircularPool>>>,
    pub total: i32,
    pub noDecimalTrigTable: Option<Rc<RefCell<NoDecimalTrigTable>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of StraightMultiProjectileWeaponPart
impl crate::java::lang::JavaCycles::JavaTrace for StraightMultiProjectileWeaponPart {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.weaponLayerCircularStaticPool, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.noDecimalTrigTable, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.weaponLayerCircularStaticPool);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.noDecimalTrigTable);
    }
}

impl crate::org::allbinary::animation::AnimationInterfaceCompositeInterface::AnimationInterfaceCompositeInterface for StraightMultiProjectileWeaponPart {
    fn getAnimationInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPart::getAnimationInterface(crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::as_BasicWeaponPart_mut(self)) }
}
impl crate::org::allbinary::game::part::PartInterface::PartInterface for StraightMultiProjectileWeaponPart {
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for StraightMultiProjectileWeaponPart {
    fn paint(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPart::paint(crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::as_BasicWeaponPart_mut(self), p1) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPart::paintThreed(crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::as_BasicWeaponPart_mut(self), p1) }
}

impl StraightMultiProjectileWeaponPart {
    

    pub fn createStraightMultiProjectileWeaponPart(mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut weaponLayerCircularStaticPool: Option<Rc<RefCell<WeaponLayerCircularPool>>>) -> Option<Rc<RefCell<dyn StraightMultiProjectileWeaponPartDyn>>> {
        return StraightMultiProjectileWeaponPart::new(animationInterface.clone(), crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer_NULL_ALLBINARY_LAYER.with(Clone::clone).clone(), weaponLayerCircularStaticPool.clone(), 2, crate::org::allbinary::game::combat::weapon::WeaponProperties::WeaponProperties_NULL_WEAPON_PROPERTIES.with(Clone::clone).clone(), { let java_argument = NoScoreable::getInstance().map(|reference| reference as Rc<RefCell<dyn ScoreableInterface>>); java_argument }, crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship_NULL_RELATIVE_RELATIONSHIP.with(Clone::clone).clone()).map(|reference| reference as Rc<RefCell<dyn StraightMultiProjectileWeaponPartDyn>>);
    }
    

    pub fn new_struct(mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponLayerCircularStaticPool: Option<Rc<RefCell<WeaponLayerCircularPool>>>, mut total: i32, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(animationInterface, sourceLayerInterface, weaponLayerCircularStaticPool, total, weaponProperties, scoreableInterface, relativeRelationship);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponLayerCircularStaticPool: Option<Rc<RefCell<WeaponLayerCircularPool>>>, mut total: i32, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(animationInterface.clone(), sourceLayerInterface.clone(), weaponProperties.clone(), scoreableInterface.clone(), relativeRelationship.clone());
        this.noDecimalTrigTable = NoDecimalTrigTable::getInstance();
        // super(...) is in the struct literal above
        this.total = total.clone();
        this.weaponLayerCircularStaticPool = weaponLayerCircularStaticPool.clone();
    }

    pub fn new(mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponLayerCircularStaticPool: Option<Rc<RefCell<WeaponLayerCircularPool>>>, mut total: i32, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(animationInterface, sourceLayerInterface, weaponLayerCircularStaticPool, total, weaponProperties, scoreableInterface, relativeRelationship);
        this
    }
    

    // throws Exception
    pub fn processScore(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut angle: i16, mut otherAngle: i16, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>) {
        let mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::getOwnerLayerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::part::weapon::StraightMultiProjectileWeaponPart::StraightMultiProjectileWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut reducedWidth: i32 = ({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(sourceLayerInterface)) } * 8 / 10);
        let mut halfWidth: i32 = (reducedWidth >> 1);
        let mut x: i32 = jcall!(self.relativeRelationship).getX();
        let mut y: i32 = jcall!(self.relativeRelationship).getY();
        let mut sine: i64 = 0_i64;
        let mut beamX: i32 = 0;
        let mut cosine: i64 = 0_i64;
        let mut beamY: i32 = 0;
        let mut weaponLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::weapon::WeaponLayer::WeaponLayerDyn>>> = None;
        let mut increment: i32 = reducedWidth / (self.total - 1);
        let mut next: i32 = -halfWidth;
        for index in (0..self.total) {
            sine = { let java_value = ((((next) as i64) * jcall!(self.noDecimalTrigTable).sin(((angle) as i32)))).clone(); java_value };
            beamX = { let java_value = ((((sine / ((({ let java_field = jcall!(self.noDecimalTrigTable).SCALE.clone(); java_field })) as i64))) as i32)).clone(); java_value };
            cosine = { let java_value = ((((next) as i64) * jcall!(self.noDecimalTrigTable).cos(((angle) as i32)))).clone(); java_value };
            beamY = { let java_value = (-(((cosine / ((({ let java_field = jcall!(self.noDecimalTrigTable).SCALE.clone(); java_field })) as i64))) as i32)).clone(); java_value };
            weaponLayer = { let java_value = (jcall!(self.weaponLayerCircularStaticPool).getInstanceWeaponLayer(sourceLayerInterface.clone(), x + beamX, y + beamY, 0, ((angle) as i32), ((otherAngle) as i32), weaponProperties.clone(), scoreableInterface.clone())).clone(); java_value };
            { let java_arguments = (weaponLayer.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>),); crate::org::allbinary::layer::LayerManager::LayerManagerDyn::append(jcall!(allbinaryLayerManager), java_arguments.0) };
            next += increment.clone();
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterfaceCompositeInterface::AnimationInterfaceCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterfaceCompositeInterface::AnimationInterfaceCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::part::PartInterface::PartInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::part::PartInterface::PartInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::part::weapon::SalvoInterface::SalvoInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::SalvoInterface::SalvoInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " StraightMultiProjectileWeaponPart BasicWeaponPart ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::part::weapon::StraightMultiProjectileWeaponPart::StraightMultiProjectileWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::StraightMultiProjectileWeaponPart::StraightMultiProjectileWeaponPartDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " StraightMultiProjectileWeaponPart BasicWeaponPart ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicWeaponPart::default_struct(),
            weaponLayerCircularStaticPool: None,
            total: 0,
            noDecimalTrigTable: None,
        }
    }
}
impl std::ops::Deref for StraightMultiProjectileWeaponPart {
    type Target = BasicWeaponPart;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for StraightMultiProjectileWeaponPart {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait StraightMultiProjectileWeaponPartDyn: crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn {
    fn as_StraightMultiProjectileWeaponPart(&self) -> &StraightMultiProjectileWeaponPart;
    fn as_StraightMultiProjectileWeaponPart_mut(&mut self) -> &mut StraightMultiProjectileWeaponPart;
}
impl StraightMultiProjectileWeaponPartDyn for StraightMultiProjectileWeaponPart {
    fn as_StraightMultiProjectileWeaponPart(&self) -> &StraightMultiProjectileWeaponPart { self }
    fn as_StraightMultiProjectileWeaponPart_mut(&mut self) -> &mut StraightMultiProjectileWeaponPart { self }
}

impl crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn for StraightMultiProjectileWeaponPart {
    fn as_BasicWeaponPart(&self) -> &crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPart { &self.base }
    fn as_BasicWeaponPart_mut(&mut self) -> &mut crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPart { &mut self.base }
}
impl crate::org::allbinary::game::part::weapon::SalvoInterface::SalvoInterface for StraightMultiProjectileWeaponPart {
    fn process(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, p2: i16, p3: i16) { crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPart::process(crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::as_BasicWeaponPart_mut(self), p1, p2, p3) }
    fn processScore(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut angle: i16, mut otherAngle: i16, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>) { Self::processScore(self, allbinaryLayerManager, angle, otherAngle, weaponProperties, scoreableInterface) }
}


