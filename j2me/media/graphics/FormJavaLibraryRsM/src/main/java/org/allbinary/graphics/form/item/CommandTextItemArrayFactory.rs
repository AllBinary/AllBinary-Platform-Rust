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
use crate::javax::microedition::lcdui::ImageItem::ImageItem;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::form::ScreenInfo::ScreenInfo;
use crate::org::allbinary::logic::VectorUtil::VectorUtil;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::logic::util::visitor::Visitor::Visitor;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use super::CommandTextItem::CommandTextItem;
use super::ABCustomItem::ABCustomItem;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CommandTextItemArrayFactory {
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub visitorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::visitor::Visitor::VisitorDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CommandTextItemArrayFactory
impl crate::java::lang::JavaCycles::JavaTrace for CommandTextItemArrayFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.list, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.visitorInterface, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.list);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.visitorInterface);
    }
}


impl CommandTextItemArrayFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut visitorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::visitor::Visitor::VisitorDyn>>>) -> Self {
        let mut this = Self {
            list: None,
            visitorInterface: None,
        };
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.visitorInterface = visitorInterface.clone();
        this
    }

    pub fn new(mut visitorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::visitor::Visitor::VisitorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(visitorInterface))))
    }
    

    pub fn getInstance(&mut self, mut vector: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>> {
        let mut vectorUtil: Option<Rc<RefCell<VectorUtil>>> = VectorUtil::getInstance();
        let mut size: i32 = jcall!(vectorUtil).getSize(vector.clone());
        jcall!(self.list).clear();
        let mut textItem: Option<Rc<RefCell<CommandTextItem>>> = None;
        let mut priorityLimit: i32 = 7;
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        let mut isLargeEnoughDisplayForBigMenu: bool = ({ let java_value = (({ let java_value = jcall!(displayInfo).isPortrait(); java_value }) && ({ let java_value = jcall!(displayInfo).getLastHeight(); java_value }) >= ({ let java_field = jcall!(ScreenInfo::getInstance()).MEDIUM_WIDTH.clone(); java_field })); java_value }) || (({ let java_value = !jcall!(displayInfo).isPortrait(); java_value }) && ({ let java_value = jcall!(displayInfo).getLastWidth(); java_value }) >= ({ let java_field = jcall!(ScreenInfo::getInstance()).MEDIUM_WIDTH.clone(); java_field }));
        if !isLargeEnoughDisplayForBigMenu && size > 3 {
            priorityLimit = 3;
        }
        let mut command: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>> = None;
        for index in (0..size) {
            command = { let java_value = ({ let erased = (jcall!(vectorUtil).elementAt(vector.clone(), index.clone())).clone(); erased.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::javax::microedition::lcdui::Command::Command>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Command::CommandDyn>>) }) }).clone(); java_value };
            if jcall!(command).getPriority() < priorityLimit {
                let mut aBoolean: Option<bool> = { let java_object = (crate::org::allbinary::logic::util::visitor::VisitorInterface::VisitorInterface::visit(&mut *jcall!(self.visitorInterface), crate::java_into_object(command.clone()))).clone(); java_object.as_ref().map(|object| { let object = object.borrow(); object.downcast_ref::<bool>().copied().or_else(|| object.downcast_ref::<Option<bool>>().copied().flatten()).expect("ClassCastException") }) };
                if aBoolean.unwrap() {
                    textItem = { let java_value = (CommandTextItem::new(command.clone(), crate::javax::microedition::lcdui::ImageItem::ImageItem_LAYOUT_DEFAULT.with(Clone::clone).clone(), { let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, backgroundBasicColor.clone(), foregroundBasicColor.clone())).clone(); java_value };
                    jcall!(self.list).add(crate::java_into_object(textItem.clone()));
                }
            }
        }
        let mut textItemArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>> = vec![None; (jcall!(self.list).size()) as usize];
        let mut size2: i32 = (textItemArray.len() as i32).clone();
        for index in (0..size2) {
            textItemArray[(index) as usize] = { let erased = (jcall!(self.list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>() { return view.clone(); } if let Some(value) = boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::form::item::CommandTextItem::CommandTextItem>>>>() { return value.clone().map(|r| r as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>) }) };
        }
        return textItemArray.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            list: None,
            visitorInterface: None,
        }
    }
}

