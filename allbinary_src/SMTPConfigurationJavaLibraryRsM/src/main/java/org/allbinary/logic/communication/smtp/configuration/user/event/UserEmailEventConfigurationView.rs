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
// package org.allbinary.logic.communication.smtp.configuration.user.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::util::HashMap::HashMap;
use crate::org::allbinary::data::tree::dom::DomNodeHelper::DomNodeHelper;
use crate::org::allbinary::data::tree::dom::DomNodeInterface::DomNodeInterface;
use crate::org::allbinary::data::tree::dom::ModDomHelper::ModDomHelper;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::w3c::dom::Document::Document;
use crate::org::w3c::dom::Node::Node;
use crate::org::w3c::dom::NodeList::NodeList;
use crate::java::lang::Exception::*;
use super::UserEmailEventConfigurationInterface::UserEmailEventConfigurationInterface;
use super::UserEmailEventConfiguration::UserEmailEventConfiguration;
use super::UserEmailEventConfigurationMapping::UserEmailEventConfigurationMapping;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct UserEmailEventConfigurationView {
    pub userEmailEventConfigurationInterface: Option<Rc<RefCell<dyn UserEmailEventConfigurationInterface>>>,
}

impl DomNodeInterface for UserEmailEventConfigurationView {
    fn toXmlNode(&mut self, mut document: Option<Rc<RefCell<Document>>>) -> Option<Rc<RefCell<Node>>> { Self::toXmlNode(self, document) }
}

impl UserEmailEventConfigurationView {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct1(mut node: Option<Rc<RefCell<Node>>>) -> Self {
        let mut this = Self {
            userEmailEventConfigurationInterface: None,
        };
        let mut childNodeList: Option<Rc<RefCell<NodeList>>> = jcall!(node).getChildNodes();
        let mut hashMap: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>> = jcall!(StdUtil::getInstance()).createHashMap();
        let mut name: String = DomNodeHelper::getTextNodeValue2(crate::org::allbinary::logic::communication::smtp::configuration::user::event::UserEmailEventConfigurationData::UserEmailEventConfigurationData_NAME.with(Clone::clone).clone(), childNodeList.clone());
        jcall!(hashMap).put(crate::java_into_object(crate::org::allbinary::logic::communication::smtp::configuration::user::event::UserEmailEventConfigurationData::UserEmailEventConfigurationData_NAME.with(Clone::clone).clone()), crate::java_into_object(name.clone()));
        let mut eventListenerClassPath: String = DomNodeHelper::getTextNodeValue2(crate::org::allbinary::logic::communication::smtp::configuration::user::event::UserEmailEventConfigurationData::UserEmailEventConfigurationData_LISTENER_CLASSPATH.with(Clone::clone).clone(), childNodeList.clone());
        jcall!(hashMap).put(crate::java_into_object(crate::org::allbinary::logic::communication::smtp::configuration::user::event::UserEmailEventConfigurationData::UserEmailEventConfigurationData_LISTENER_CLASSPATH.with(Clone::clone).clone()), crate::java_into_object(eventListenerClassPath.clone()));
        this.setUserEmailEventConfigurationInterface((UserEmailEventConfiguration::new1(hashMap.clone())).clone().map(|reference| reference as Rc<RefCell<dyn UserEmailEventConfigurationInterface>>));
        this
    }

    pub fn new1(mut node: Option<Rc<RefCell<Node>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct1(node))))
    }
    

    pub fn new_struct1_UserEmailEventConfigurationInterface(mut userEmailEventConfigurationInterface: Option<Rc<RefCell<dyn UserEmailEventConfigurationInterface>>>) -> Self {
        let mut this = Self {
            userEmailEventConfigurationInterface: None,
        };
        this.setUserEmailEventConfigurationInterface(userEmailEventConfigurationInterface.clone());
        this
    }

    pub fn new1_UserEmailEventConfigurationInterface(mut userEmailEventConfigurationInterface: Option<Rc<RefCell<dyn UserEmailEventConfigurationInterface>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct1_UserEmailEventConfigurationInterface(userEmailEventConfigurationInterface))))
    }
    

    // throws Exception
    pub fn toXmlNode(&mut self, mut document: Option<Rc<RefCell<Document>>>) -> Option<Rc<RefCell<Node>>> {
        let mut userEmailEventConfigurationMapping: Option<Rc<RefCell<UserEmailEventConfigurationMapping>>> = UserEmailEventConfigurationMapping::new(self.getUserEmailEventConfigurationInterface());
        let mut hashMap: Option<Rc<RefCell<HashMap<crate::JavaObject, crate::JavaObject>>>> = jcall!(userEmailEventConfigurationMapping).toHashMap();
        let mut node: Option<Rc<RefCell<Node>>> = ModDomHelper::createNameValueNodes_Document_String_HashMap(document.clone(), crate::org::allbinary::logic::communication::smtp::configuration::user::event::UserEmailEventConfigurationData::UserEmailEventConfigurationData_NAME.with(Clone::clone).clone(), hashMap.clone());
        return node.clone();
    }
    

    pub fn getUserEmailEventConfigurationInterface(&mut self) -> Option<Rc<RefCell<dyn UserEmailEventConfigurationInterface>>> {
        return self.userEmailEventConfigurationInterface.clone();
    }
    

    pub fn setUserEmailEventConfigurationInterface(&mut self, mut userEmailEventConfigurationInterface: Option<Rc<RefCell<dyn UserEmailEventConfigurationInterface>>>) {
        self.userEmailEventConfigurationInterface = userEmailEventConfigurationInterface.clone();
    }
}

