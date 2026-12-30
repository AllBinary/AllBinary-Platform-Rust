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
// package org.allbinary.game.paint
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::paint::NullPaintable::NullPaintable;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::graphics::paint::StatePaintable::StatePaintable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicGameDemoPaintable {
    pub base: StatePaintable,
    pub mainDemoStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub ownershipPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub helpPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
    pub currentStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicGameDemoPaintable
impl crate::java::lang::JavaCycles::JavaTrace for BasicGameDemoPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.mainDemoStatePaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ownershipPaintable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.helpPaintableInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.currentStatePaintable, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.mainDemoStatePaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ownershipPaintable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.helpPaintableInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.currentStatePaintable);
    }
}


impl BasicGameDemoPaintable {
    

    pub fn new_struct(mut mainDemoStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut ownershipPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut helpPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(mainDemoStatePaintable, ownershipPaintable, helpPaintableInterface);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut mainDemoStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut ownershipPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut helpPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        let this: &mut Self = self;
    this.base = StatePaintable::new_struct();
        this.currentStatePaintable = NullPaintable::getInstance();
        this.mainDemoStatePaintable = mainDemoStatePaintable.clone();
        { let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::setCurrentStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        this.ownershipPaintable = ownershipPaintable.clone();
        this.helpPaintableInterface = helpPaintableInterface.clone();
    }

    pub fn new(mut mainDemoStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut ownershipPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut helpPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(mainDemoStatePaintable, ownershipPaintable, helpPaintableInterface);
        this
    }
    

    pub fn setState(&mut self, mut state: i32) {
        if state == 0 {
            { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::getMainDemoStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::setCurrentStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else if state == 1 {
            { let java_arguments = (self.helpPaintableInterface.clone(),); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::setCurrentStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        } else {
            { let java_arguments = (self.ownershipPaintable.clone(),); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::setCurrentStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface::paint(&mut *jcall!({ let java_arguments = (); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::getCurrentStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }), graphics.clone());
    }
    

    pub fn getHelpPaintableInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.helpPaintableInterface.clone();
    }
    

    pub fn setCurrentStatePaintable(&mut self, mut currentStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) {
        self.currentStatePaintable = currentStatePaintable.clone();
    }
    

    pub fn getCurrentStatePaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.currentStatePaintable.clone();
    }
    

    pub fn getMainDemoStatePaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> {
        return self.mainDemoStatePaintable.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::StateControlledInterface::StateControlledInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::StateControlledInterface::StateControlledInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicGameDemoPaintable StatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicGameDemoPaintable StatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " BasicGameDemoPaintable StatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: StatePaintable::new_struct(),
            mainDemoStatePaintable: None,
            ownershipPaintable: None,
            helpPaintableInterface: None,
            currentStatePaintable: None,
        }
    }
}
impl std::ops::Deref for BasicGameDemoPaintable {
    type Target = StatePaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicGameDemoPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait BasicGameDemoPaintableDyn: crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn {
    fn as_BasicGameDemoPaintable(&self) -> &BasicGameDemoPaintable;
    fn as_BasicGameDemoPaintable_mut(&mut self) -> &mut BasicGameDemoPaintable;
    fn getHelpPaintableInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { BasicGameDemoPaintable::getHelpPaintableInterface(self.as_BasicGameDemoPaintable_mut()) }
    fn setCurrentStatePaintable(&mut self, mut currentStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>) { BasicGameDemoPaintable::setCurrentStatePaintable(self.as_BasicGameDemoPaintable_mut(), currentStatePaintable) }
    fn getCurrentStatePaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { BasicGameDemoPaintable::getCurrentStatePaintable(self.as_BasicGameDemoPaintable_mut()) }
    fn getMainDemoStatePaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>> { BasicGameDemoPaintable::getMainDemoStatePaintable(self.as_BasicGameDemoPaintable_mut()) }
}
impl BasicGameDemoPaintableDyn for BasicGameDemoPaintable {
    fn as_BasicGameDemoPaintable(&self) -> &BasicGameDemoPaintable { self }
    fn as_BasicGameDemoPaintable_mut(&mut self) -> &mut BasicGameDemoPaintable { self }
}

impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for BasicGameDemoPaintable {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base }
}
impl crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn for BasicGameDemoPaintable {
    fn as_StatePaintable(&self) -> &crate::org::allbinary::graphics::paint::StatePaintable::StatePaintable { &self.base }
    fn as_StatePaintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::StatePaintable::StatePaintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for BasicGameDemoPaintable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}
impl crate::org::allbinary::graphics::displayable::StateControlledInterface::StateControlledInterface for BasicGameDemoPaintable {
    fn setState(&mut self, mut state: i32) { Self::setState(self, state) }
}


