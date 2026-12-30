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
// package org.allbinary.game.combat.damage
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::rand::MyRandomFactory::MyRandomFactory;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorArrayIndexer::BasicColorArrayIndexer;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::color::BasicColorSetUtil::BasicColorSetUtil;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::logic::java::character::CharArrayFactory::CharArrayFactory;
use crate::org::allbinary::logic::math::PrimitiveLongUtil::PrimitiveLongUtil;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::org::allbinary::view::ViewPosition::ViewPosition;
use crate::org::allbinary::view::ViewPositionBase::ViewPositionBase;
use super::DamageFloaters::DamageFloaters;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PtsDamageFloaters {
    pub base: DamageFloaters,
    pub basicSetColorUtil: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorSetUtil::BasicColorSetUtilDyn>>>,
    pub layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>,
    pub lastDamage: Vec<i32>,
    pub lastDamageString: Vec<Vec<char>>,
    pub lastDamageStringSizeArray: Vec<i32>,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub primitiveLongUtil: Option<Rc<RefCell<PrimitiveLongUtil>>>,
    pub myRandomFactory: Option<Rc<RefCell<MyRandomFactory>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PtsDamageFloaters
impl crate::java::lang::JavaCycles::JavaTrace for PtsDamageFloaters {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicSetColorUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.layerInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.primitiveLongUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myRandomFactory, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicSetColorUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.layerInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.primitiveLongUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myRandomFactory);
    }
}

pub static PtsDamageFloaters_basicColorArrayIndexer: crate::JavaStatic<Option<Rc<RefCell<BasicColorArrayIndexer>>>> = crate::JavaStatic::new(|| BasicColorArrayIndexer::new({ let java_argument = vec![({ let java_field = jcall!(BasicColorFactory::getInstance()).WHITE.clone(); java_field }).clone(), ({ let java_field = jcall!(BasicColorFactory::getInstance()).RED.clone(); java_field }).clone(), ({ let java_field = jcall!(BasicColorFactory::getInstance()).YELLOW.clone(); java_field }).clone(), ({ let java_field = jcall!(BasicColorFactory::getInstance()).BLUE.clone(); java_field }).clone()]; java_argument }));

impl PtsDamageFloaters {
    

    pub fn new_struct(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Self {
        let mut this = Self {
            base: DamageFloaters::new_struct(),
            basicSetColorUtil: None,
            layerInterface: None,
            lastDamage: Vec::new(),
            lastDamageString: Vec::new(),
            lastDamageStringSizeArray: Vec::new(),
            circularIndexUtil: None,
            primitiveLongUtil: None,
            myRandomFactory: None,
        };
        this.basicSetColorUtil = BasicColorSetUtil::getInstance();
        this.lastDamage = vec![0; (5) as usize];
        this.lastDamageString = vec![vec!['\0'; (0) as usize]; (5) as usize];
        this.lastDamageStringSizeArray = vec![0; (5) as usize];
        this.circularIndexUtil = CircularIndexUtil::createInstance(5);
        this.myRandomFactory = MyRandomFactory::getInstance();
        this.primitiveLongUtil = { let java_value = (PrimitiveLongUtil::createPowerOfTen(100000)).clone(); java_value };
        this.layerInterface = layerInterface.clone();
        let mut CHAR_ARRAY: Vec<char> = jcall!(CharArrayFactory::getInstance()).getZeroCharArray();
        for index in (0..=(this.lastDamageString.len() as i32) - 1).rev() {
            { let java_index = (index) as usize; this.lastDamageString[java_index] = CHAR_ARRAY.clone(); };
        }
        this
    }

    pub fn new(mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(layerInterface)))))
    }
    

    pub fn add(&mut self, mut damage: i32) {
        let mut index: i32 = jcall!(self.circularIndexUtil).getIndex();
        { let java_index = (index) as usize; self.lastDamage[java_index] = damage.clone(); };
        { let java_index = (index) as usize; self.lastDamageString[java_index] = jcall!(self.primitiveLongUtil).getCharArray(self.lastDamage[(index) as usize].clone()); };
        { let java_index = (index) as usize; self.lastDamageStringSizeArray[java_index] = jcall!(self.primitiveLongUtil).getCurrentTotalDigits(); };
        jcall!(self.circularIndexUtil).next();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> = crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer::part_view((self.layerInterface).clone());
        let mut x: i32 = jcall!(viewPosition).getX();
        let mut y: i32 = jcall!(viewPosition).getY();
        for index in (0..=(self.lastDamage.len() as i32) - 1).rev() {
            if self.lastDamage[(index) as usize] != 0 {
                let mut delta: i32 = 10 * (index + 2);
                { let java_receiver = self.basicSetColorUtil.clone(); let java_arguments = (graphics.clone(), { let java_argument = jcall!(PtsDamageFloaters_basicColorArrayIndexer.with(Clone::clone)).get(); java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0, java_arguments.1); };
                { let java_receiver = graphics.clone(); let java_arguments = (self.lastDamageString[(index) as usize].clone(), 0, self.lastDamageStringSizeArray[(index) as usize].clone(), x - jcall!(self.myRandomFactory).getNextInt(delta.clone()), y - delta, 0,); jcall!(java_receiver).drawChars(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); };
                jcall!(PtsDamageFloaters_basicColorArrayIndexer.with(Clone::clone)).next();
            }
            { let java_index = (index) as usize; self.lastDamage[java_index] = 0; };
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PtsDamageFloaters DamageFloaters Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloatersDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloatersDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PtsDamageFloaters DamageFloaters Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloatersDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloatersDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " PtsDamageFloaters DamageFloaters Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: DamageFloaters::new_struct(),
            basicSetColorUtil: None,
            layerInterface: None,
            lastDamage: Vec::new(),
            lastDamageString: Vec::new(),
            lastDamageStringSizeArray: Vec::new(),
            circularIndexUtil: None,
            primitiveLongUtil: None,
            myRandomFactory: None,
        }
    }
}
impl std::ops::Deref for PtsDamageFloaters {
    type Target = DamageFloaters;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PtsDamageFloaters {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloatersDyn for PtsDamageFloaters {
    fn as_DamageFloaters(&self) -> &crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloaters { &self.base }
    fn as_DamageFloaters_mut(&mut self) -> &mut crate::org::allbinary::game::combat::damage::DamageFloaters::DamageFloaters { &mut self.base }
    fn add(&mut self, mut damage: i32) { Self::add(self, damage) }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for PtsDamageFloaters {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for PtsDamageFloaters {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


