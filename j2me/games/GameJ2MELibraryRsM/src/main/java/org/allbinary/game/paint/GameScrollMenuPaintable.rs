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
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::ColorChangeEventHandler::ColorChangeEventHandler;
use crate::org::allbinary::graphics::color::ColorChangeListener::ColorChangeListener;
use crate::org::allbinary::graphics::form::FormPaintable::FormPaintable;
use crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm;
use crate::org::allbinary::graphics::form::item::ABStringComponent::ABStringComponent;
use crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItem;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use super::BasicGameDemoPaintable::BasicGameDemoPaintable;
use super::MainGameDemoStatePaintable::MainGameDemoStatePaintable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameScrollMenuPaintable {
    pub base: BasicGameDemoPaintable,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameScrollMenuPaintable
impl crate::java::lang::JavaCycles::JavaTrace for GameScrollMenuPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl ColorChangeListener for GameScrollMenuPaintable {
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for GameScrollMenuPaintable {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}

impl GameScrollMenuPaintable {
    

    pub fn new_struct(mut mainDemoStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut ownershipPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut helpPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(mainDemoStatePaintable, ownershipPaintable, helpPaintableInterface, basicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut mainDemoStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut ownershipPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut helpPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base = BasicGameDemoPaintable::new_struct(mainDemoStatePaintable.clone(), ownershipPaintable.clone(), helpPaintableInterface.clone());
        // super(...) is in the struct literal above
        { let java_arguments = (basicColor.clone(),); crate::org::allbinary::game::paint::GameScrollMenuPaintable::GameScrollMenuPaintableDyn::setColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::GameScrollMenuPaintable::GameScrollMenuPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        jcall!(ColorChangeEventHandler::getInstance()).addListenerInterface(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this))));
    }

    pub fn new(mut mainDemoStatePaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut ownershipPaintable: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut helpPaintableInterface: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(mainDemoStatePaintable, ownershipPaintable, helpPaintableInterface, basicColor);
        this
    }
    

    pub fn setState(&mut self, mut state: i32) {
        { let java_arguments = ({ let java_arguments = (); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::getMainDemoStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::GameScrollMenuPaintable::GameScrollMenuPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) },); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::setCurrentStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::GameScrollMenuPaintable::GameScrollMenuPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
    }
    

    pub fn setColor(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let mut mainGameDemoStatePaintable: Option<Rc<RefCell<MainGameDemoStatePaintable>>> = ({ let java_arguments = (); crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::getMainDemoStatePaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::paint::GameScrollMenuPaintable::GameScrollMenuPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<MainGameDemoStatePaintable>() }, "ClassCastException: not a MainGameDemoStatePaintable"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<MainGameDemoStatePaintable>) } });
        let mut formPaintable: Option<Rc<RefCell<FormPaintable>>> = (jcall!(mainGameDemoStatePaintable).getMenuPaintableInterface()).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<FormPaintable>() }, "ClassCastException: not a FormPaintable"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<FormPaintable>) } });
        let mut scrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> = (jcall!(formPaintable).getForm()).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        jcall!(jcall!(mainGameDemoStatePaintable).getOwnershipPaintableInterface()).setBasicColorP(basicColor.clone());
        jcall!(scrollSelectionForm).setButtonBasicColor(basicColor.clone());
        let mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItemDyn>>> = None;
        let mut stringComponent: Option<Rc<RefCell<ABStringComponent>>> = None;
        for index in (0..={ let java_bound = jcall!(scrollSelectionForm).size() - 1; java_bound }).rev() {
            item = { let java_value = ((jcall!(scrollSelectionForm).get(index.clone())).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItemDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"))).clone(); java_value };
            stringComponent = { let java_value = (jcall!(item).getLabelStringComponent()).clone(); java_value };
            if !crate::java::lang::JavaSelf::java_is_null(&(stringComponent)) {
                jcall!(stringComponent).setForegroundBasicColor(basicColor.clone());
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ColorChangeListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ColorChangeListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::displayable::StateControlledInterface::StateControlledInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::StateControlledInterface::StateControlledInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::ColorChangeListener::ColorChangeListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " GameScrollMenuPaintable BasicGameDemoPaintable StatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::GameScrollMenuPaintable::GameScrollMenuPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::GameScrollMenuPaintable::GameScrollMenuPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " GameScrollMenuPaintable BasicGameDemoPaintable StatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " GameScrollMenuPaintable BasicGameDemoPaintable StatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " GameScrollMenuPaintable BasicGameDemoPaintable StatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicGameDemoPaintable::default_struct(),
        }
    }
}
impl std::ops::Deref for GameScrollMenuPaintable {
    type Target = BasicGameDemoPaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameScrollMenuPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait GameScrollMenuPaintableDyn: crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn {
    fn as_GameScrollMenuPaintable(&self) -> &GameScrollMenuPaintable;
    fn as_GameScrollMenuPaintable_mut(&mut self) -> &mut GameScrollMenuPaintable;
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { GameScrollMenuPaintable::onEvent(self.as_GameScrollMenuPaintable_mut(), eventObject) }
    fn setColor(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { GameScrollMenuPaintable::setColor(self.as_GameScrollMenuPaintable_mut(), basicColor) }
}
impl GameScrollMenuPaintableDyn for GameScrollMenuPaintable {
    fn as_GameScrollMenuPaintable(&self) -> &GameScrollMenuPaintable { self }
    fn as_GameScrollMenuPaintable_mut(&mut self) -> &mut GameScrollMenuPaintable { self }
}

impl crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn for GameScrollMenuPaintable {
    fn as_BasicGameDemoPaintable(&self) -> &crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintable { &self.base }
    fn as_BasicGameDemoPaintable_mut(&mut self) -> &mut crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for GameScrollMenuPaintable {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base.base }
}
impl crate::org::allbinary::graphics::paint::StatePaintable::StatePaintableDyn for GameScrollMenuPaintable {
    fn as_StatePaintable(&self) -> &crate::org::allbinary::graphics::paint::StatePaintable::StatePaintable { &self.base.base }
    fn as_StatePaintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::StatePaintable::StatePaintable { &mut self.base.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for GameScrollMenuPaintable {
    fn paint(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintable::paint(crate::org::allbinary::game::paint::BasicGameDemoPaintable::BasicGameDemoPaintableDyn::as_BasicGameDemoPaintable_mut(self), p1) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}
impl crate::org::allbinary::graphics::displayable::StateControlledInterface::StateControlledInterface for GameScrollMenuPaintable {
    fn setState(&mut self, mut state: i32) { Self::setState(self, state) }
}


