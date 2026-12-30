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
// package org.allbinary.graphics.form.item
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Command::Command;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use super::ABTextItem::ABTextItem;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CommandTextItem {
    pub base: ABTextItem,
    pub command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CommandTextItem
impl crate::java::lang::JavaCycles::JavaTrace for CommandTextItem {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.command, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.command);
    }
}

impl crate::org::allbinary::graphics::form::item::ABCustomItemInterface::ABCustomItemInterface for CommandTextItem {
}
impl crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface for CommandTextItem {
    fn setOwner(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>>) { crate::org::microemu::graphics::form::item::TextItem::TextItem::setOwner(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1) }
    fn getMinimumWidth(&mut self) -> i32 { crate::org::microemu::graphics::form::item::TextItem::TextItem::getMinimumWidth(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self)) }
    fn getMinimumHeight(&mut self) -> i32 { crate::org::microemu::graphics::form::item::TextItem::TextItem::getMinimumHeight(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self)) }
    fn getLabel(&mut self) -> String { crate::org::microemu::graphics::form::item::CustomItem::CustomItem::getLabel(crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn::as_CustomItem_mut(self)) }
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::microemu::graphics::form::item::TextItem::TextItem::paintXY(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1, p2, p3) }
    fn paintUnselected(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::microemu::graphics::form::item::TextItem::TextItem::paintUnselected(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1, p2, p3) }
}

impl CommandTextItem {
    

    pub fn new_struct(mut command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut layout: i32, mut altText: String, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(command, layout, altText, backgroundBasicColor, foregroundBasicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut layout: i32, mut altText: String, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct({ let java_argument = jcall!(command).getLabel(); java_argument }, layout.clone(), altText.clone(), backgroundBasicColor.clone(), foregroundBasicColor.clone());
        // super(...) is in the struct literal above
        this.command = command.clone();
    }

    pub fn new(mut command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>, mut layout: i32, mut altText: String, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(command, layout, altText, backgroundBasicColor, foregroundBasicColor);
        this
    }
    

    pub fn isFocusable(&mut self) -> bool {
        return true;
    }
    

    pub fn getCommand(&mut self) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>> {
        return self.command.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItemInterface::ABCustomItemInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItemInterface::ABCustomItemInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItemInterface::CustomItemInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CommandTextItem ABTextItem TextItem CustomCustomItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::TextItem::TextItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::TextItem::TextItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " CommandTextItem ABTextItem TextItem CustomCustomItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::TextItem::TextItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::TextItem::TextItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " CommandTextItem ABTextItem TextItem CustomCustomItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::TextItem::TextItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::TextItem::TextItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " CommandTextItem ABTextItem TextItem CustomCustomItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " CommandTextItem ABTextItem TextItem CustomCustomItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " CommandTextItem ABTextItem TextItem CustomCustomItem ABCustomItem CustomItem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ABTextItem::default_struct(),
            command: None,
        }
    }
}
impl std::ops::Deref for CommandTextItem {
    type Target = ABTextItem;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CommandTextItem {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItemDyn for CommandTextItem {
    fn as_ABTextItem(&self) -> &crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItem { &self.base }
    fn as_ABTextItem_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::item::ABTextItem::ABTextItem { &mut self.base }
}
impl crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn for CommandTextItem {
    fn as_ABCustomItem(&self) -> &crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem { &self.base.base.base.base }
    fn as_ABCustomItem_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem { &mut self.base.base.base.base }
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::microemu::graphics::form::item::TextItem::TextItem::paintXY(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1, p2, p3) }
    fn paintUnselected(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::microemu::graphics::form::item::TextItem::TextItem::paintUnselected(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1, p2, p3) }
    fn preMeasurement(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItem::preMeasurement(crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn::as_CustomCustomItem_mut(self), p1) }
}
impl crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn for CommandTextItem {
    fn as_CustomCustomItem(&self) -> &crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItem { &self.base.base.base }
    fn as_CustomCustomItem_mut(&mut self) -> &mut crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItem { &mut self.base.base.base }
    fn getMinContentHeight(&mut self) -> i32 { crate::org::microemu::graphics::form::item::TextItem::TextItem::getMinContentHeight(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self)) }
    fn getMinContentWidth(&mut self) -> i32 { crate::org::microemu::graphics::form::item::TextItem::TextItem::getMinContentWidth(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self)) }
    fn getPrefContentHeight(&mut self, p1: i32) -> i32 { crate::org::microemu::graphics::form::item::TextItem::TextItem::getPrefContentHeight(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1) }
    fn getPrefContentWidth(&mut self, p1: i32) -> i32 { crate::org::microemu::graphics::form::item::TextItem::TextItem::getPrefContentWidth(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1) }
}
impl crate::org::microemu::graphics::form::item::TextItem::TextItemDyn for CommandTextItem {
    fn as_TextItem(&self) -> &crate::org::microemu::graphics::form::item::TextItem::TextItem { &self.base.base }
    fn as_TextItem_mut(&mut self) -> &mut crate::org::microemu::graphics::form::item::TextItem::TextItem { &mut self.base.base }
}
impl crate::org::microemu::graphics::form::item::CustomItem::CustomItemDyn for CommandTextItem {
    fn as_CustomItem(&self) -> &crate::org::microemu::graphics::form::item::CustomItem::CustomItem { &self.base.base.base.base.base }
    fn as_CustomItem_mut(&mut self) -> &mut crate::org::microemu::graphics::form::item::CustomItem::CustomItem { &mut self.base.base.base.base.base }
    fn getMinimumHeight(&mut self) -> i32 { crate::org::microemu::graphics::form::item::TextItem::TextItem::getMinimumHeight(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self)) }
    fn getMinimumWidth(&mut self) -> i32 { crate::org::microemu::graphics::form::item::TextItem::TextItem::getMinimumWidth(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self)) }
    fn isFocusable(&mut self) -> bool { Self::isFocusable(self) }
    fn keyPressed(&mut self, p1: i32) { crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItem::keyPressed(crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn::as_CustomCustomItem_mut(self), p1) }
    fn paint(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) -> i32 { crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItem::paint(crate::org::microemu::graphics::form::item::CustomCustomItem::CustomCustomItemDyn::as_CustomCustomItem_mut(self), p1) }
    fn setOwner(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Screen::ScreenDyn>>>) { crate::org::microemu::graphics::form::item::TextItem::TextItem::setOwner(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1) }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for CommandTextItem {
    fn updateMeasurement(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::microemu::graphics::form::item::TextItem::TextItem::updateMeasurement(crate::org::microemu::graphics::form::item::TextItem::TextItemDyn::as_TextItem_mut(self), p1) }
}


