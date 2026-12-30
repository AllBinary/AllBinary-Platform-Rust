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
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::NullAnimationFactory::NullAnimationFactory;
use crate::org::allbinary::game::combat::weapon::WeaponProperties::WeaponProperties;
use crate::org::allbinary::game::part::PartInterface::PartInterface;
use crate::org::allbinary::game::score::NoScoreable::NoScoreable;
use crate::org::allbinary::game::score::ScoreableInterface::ScoreableInterface;
use crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::view::ViewPositionBase::ViewPositionBase;
use crate::java::lang::Exception::*;
use super::SalvoInterface::SalvoInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicWeaponPart {
    pub animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>,
    pub ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>,
    pub weaponProperties: Option<Rc<RefCell<WeaponProperties>>>,
    pub scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>,
    pub relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicWeaponPart
impl crate::java::lang::JavaCycles::JavaTrace for BasicWeaponPart {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ownerLayerInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.weaponProperties, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.scoreableInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.relativeRelationship, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ownerLayerInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.weaponProperties);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.scoreableInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.relativeRelationship);
    }
}

pub static BasicWeaponPart_NULL_BASIC_WEAPON_PART: crate::JavaStatic<Option<Rc<RefCell<dyn BasicWeaponPartDyn>>>> = crate::JavaStatic::new(|| BasicWeaponPart::createBasicWeaponPart({ let java_argument = jcall!(NullAnimationFactory::getFactoryInstance()).getInstance(0); java_argument }));
impl PartInterface for BasicWeaponPart {
}
impl crate::org::allbinary::animation::AnimationInterfaceCompositeInterface::AnimationInterfaceCompositeInterface for BasicWeaponPart {
    fn getAnimationInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { Self::getAnimationInterface(self) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for BasicWeaponPart {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}
impl SalvoInterface for BasicWeaponPart {
    fn process(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut angle: i16, mut otherAngle: i16) { Self::process(self, allbinaryLayerManager, angle, otherAngle) }
    fn processScore(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut angle: i16, mut otherAngle: i16, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>) { Self::processScore(self, allbinaryLayerManager, angle, otherAngle, weaponProperties, scoreableInterface) }
}

impl BasicWeaponPart {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn createBasicWeaponPart(mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn BasicWeaponPartDyn>>> {
        return BasicWeaponPart::new(animationInterface.clone(), crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer_NULL_ALLBINARY_LAYER.with(Clone::clone).clone(), crate::org::allbinary::game::combat::weapon::WeaponProperties::WeaponProperties_NULL_WEAPON_PROPERTIES.with(Clone::clone).clone(), { let java_argument = NoScoreable::getInstance().map(|reference| reference as Rc<RefCell<dyn ScoreableInterface>>); java_argument }, crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship_NULL_RELATIVE_RELATIONSHIP.with(Clone::clone).clone()).map(|reference| reference as Rc<RefCell<dyn BasicWeaponPartDyn>>);
    }
    

    pub fn new_struct(mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(animationInterface, sourceLayerInterface, weaponProperties, scoreableInterface, relativeRelationship);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) {
        let this: &mut Self = self;
        this.animationInterface = jcall!(NullAnimationFactory::getFactoryInstance()).getInstance(0);
        this.ownerLayerInterface = crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer_NULL_ALLBINARY_LAYER.with(Clone::clone).clone();
        this.weaponProperties = crate::org::allbinary::game::combat::weapon::WeaponProperties::WeaponProperties_NULL_WEAPON_PROPERTIES.with(Clone::clone).clone();
        this.scoreableInterface = NoScoreable::getInstance().map(|reference| reference as Rc<RefCell<dyn ScoreableInterface>>);
        this.relativeRelationship = crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship_NULL_RELATIVE_RELATIONSHIP.with(Clone::clone).clone();
        { let java_arguments = (sourceLayerInterface.clone(), weaponProperties.clone(), scoreableInterface.clone(), relativeRelationship.clone(),); crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::init(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3) };
        { let java_arguments = (animationInterface.clone(),); crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::setAnimationInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
    }

    pub fn new(mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(animationInterface, sourceLayerInterface, weaponProperties, scoreableInterface, relativeRelationship);
        this
    }
    

    pub fn init(&mut self, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) {
        { let java_arguments = (sourceLayerInterface.clone(),); crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::setOwnerLayerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_arguments = (weaponProperties.clone(),); crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::setWeaponProperties(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        self.scoreableInterface = scoreableInterface.clone();
        self.relativeRelationship = relativeRelationship.clone();
    }
    

    // throws Exception
    pub fn process(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut angle: i16, mut otherAngle: i16) {
        { let java_arguments = (allbinaryLayerManager.clone(), angle.clone(), otherAngle.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::getWeaponProperties(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, self.scoreableInterface.clone(),); <dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>::processScore(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4) };
    }
    

    // throws Exception
    pub fn processScore(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut angle: i16, mut otherAngle: i16, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>) {
        panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = ({ let java_field = jcall!(CommonStrings::getInstance()).NOT_IMPLEMENTED.clone(); java_field }).clone(); java_argument })));
    }
    

    pub fn getOwnerLayerInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> {
        return self.ownerLayerInterface.clone();
    }
    

    pub fn setOwnerLayerInterface(&mut self, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        self.ownerLayerInterface = ownerLayerInterface.clone();
    }
    

    pub fn getAnimationInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        return self.animationInterface.clone();
    }
    

    pub fn setAnimationInterface(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) {
        self.animationInterface = animationInterface.clone();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> = crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::part_view(({ let java_arguments = (); crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn::getOwnerLayerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone());
        let mut viewX: i32 = jcall!(viewPosition).getX();
        let mut viewY: i32 = jcall!(viewPosition).getY();
        jcall!(self.animationInterface).paintXY(graphics.clone(), viewX.clone(), viewY.clone());
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    pub fn getWeaponProperties(&mut self) -> Option<Rc<RefCell<WeaponProperties>>> {
        return self.weaponProperties.clone();
    }
    

    pub fn setWeaponProperties(&mut self, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>) {
        self.weaponProperties = weaponProperties.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn PartInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PartInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::animation::AnimationInterfaceCompositeInterface::AnimationInterfaceCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::animation::AnimationInterfaceCompositeInterface::AnimationInterfaceCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn SalvoInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn SalvoInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::part::PartInterface::PartInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicWeaponPart ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            animationInterface: None,
            ownerLayerInterface: None,
            weaponProperties: None,
            scoreableInterface: None,
            relativeRelationship: None,
        }
    }
}
pub trait BasicWeaponPartDyn: std::any::Any + crate::org::allbinary::game::part::weapon::SalvoInterface::SalvoInterface {
    fn as_BasicWeaponPart(&self) -> &BasicWeaponPart;
    fn as_BasicWeaponPart_mut(&mut self) -> &mut BasicWeaponPart;
    fn init(&mut self, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) { BasicWeaponPart::init(self.as_BasicWeaponPart_mut(), sourceLayerInterface, weaponProperties, scoreableInterface, relativeRelationship) }
    fn getOwnerLayerInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> { BasicWeaponPart::getOwnerLayerInterface(self.as_BasicWeaponPart_mut()) }
    fn setOwnerLayerInterface(&mut self, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { BasicWeaponPart::setOwnerLayerInterface(self.as_BasicWeaponPart_mut(), ownerLayerInterface) }
    fn getAnimationInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { BasicWeaponPart::getAnimationInterface(self.as_BasicWeaponPart_mut()) }
    fn setAnimationInterface(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) { BasicWeaponPart::setAnimationInterface(self.as_BasicWeaponPart_mut(), animationInterface) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { BasicWeaponPart::paint(self.as_BasicWeaponPart_mut(), graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { BasicWeaponPart::paintThreed(self.as_BasicWeaponPart_mut(), graphics) }
    fn getWeaponProperties(&mut self) -> Option<Rc<RefCell<WeaponProperties>>> { BasicWeaponPart::getWeaponProperties(self.as_BasicWeaponPart_mut()) }
    fn setWeaponProperties(&mut self, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>) { BasicWeaponPart::setWeaponProperties(self.as_BasicWeaponPart_mut(), weaponProperties) }
}
impl BasicWeaponPartDyn for BasicWeaponPart {
    fn as_BasicWeaponPart(&self) -> &BasicWeaponPart { self }
    fn as_BasicWeaponPart_mut(&mut self) -> &mut BasicWeaponPart { self }
}


