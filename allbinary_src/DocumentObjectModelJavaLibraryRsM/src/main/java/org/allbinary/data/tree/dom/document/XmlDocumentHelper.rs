// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.data.tree.dom.document
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::io::ByteArrayOutputStream::ByteArrayOutputStream;
use crate::java::io::StringReader::StringReader;
use crate::java::io::StringWriter::StringWriter;
use crate::java::io::Writer::Writer;
// use crate::javax::xml::parsers::DocumentBuilderFactory::DocumentBuilderFactory;
// use crate::javax::xml::transform::OutputKeys::OutputKeys;
// use crate::javax::xml::transform::Transformer::Transformer;
// use crate::javax::xml::transform::TransformerConfigurationException::TransformerConfigurationException;
// use crate::javax::xml::transform::TransformerFactory::TransformerFactory;
// use crate::javax::xml::transform::dom::DOMSource::DOMSource;
// use crate::javax::xml::transform::stream::StreamResult::StreamResult;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use crate::org::allbinary::logic::java::characters::CharacterSetData::CharacterSetData;
use crate::org::w3c::dom::Document::Document;
use crate::org::xml::sax::InputSource::InputSource;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct XmlDocumentHelper {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub INDENT_NUMBER: String,
    pub indent: i32,
    pub ignoreDeclaration: bool,
}

pub static XmlDocumentHelper_instance: crate::JavaStatic<Option<Rc<RefCell<XmlDocumentHelper>>>> = crate::JavaStatic::new(|| XmlDocumentHelper::new());

impl XmlDocumentHelper {
    

    pub fn getInstance() -> Option<Rc<RefCell<XmlDocumentHelper>>> {
        return XmlDocumentHelper_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            INDENT_NUMBER: String::new(),
            indent: 0,
            ignoreDeclaration: false,
        };
        this.logUtil = LogUtil::getInstance();
        this.INDENT_NUMBER = String::from("indent-number");
        this.init(4, true);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // synchronized
    pub fn init(&mut self, mut indent: i32, mut ignoreDeclaration: bool) {
        self.indent = indent.clone();
        self.ignoreDeclaration = ignoreDeclaration.clone();
    }
    

    // throws TransformerConfigurationException
    pub fn createTransformer2(&mut self, mut indent: i32, mut ignoreDeclaration: bool) -> Option<Rc<RefCell<Transformer>>> {
        let mut booleanFactory: Option<Rc<RefCell<BooleanFactory>>> = BooleanFactory::getInstance();
        let mut transformerFactory: Option<Rc<RefCell<TransformerFactory>>> = TransformerFactory::newInstance();
        jcall!(transformerFactory).setAttribute(self.INDENT_NUMBER.clone(), indent.clone());
        let mut transformer: Option<Rc<RefCell<Transformer>>> = jcall!(transformerFactory).newTransformer();
        jcall!(transformer).setOutputProperty(unsafe { crate::javax::xml::transform::OutputKeys::OutputKeys_ENCODING.clone() }.clone(), ({ let java_field = jcall!(CharacterSetData::getInstance()).UTF_8.clone(); java_field }).clone());
        jcall!(transformer).setOutputProperty(unsafe { crate::javax::xml::transform::OutputKeys::OutputKeys_OMIT_XML_DECLARATION.clone() }.clone(), (if ignoreDeclaration { ({ let java_field = jcall!(booleanFactory).YES.clone(); java_field }).clone() } else { ({ let java_field = jcall!(booleanFactory).NO.clone(); java_field }).clone() }));
        jcall!(transformer).setOutputProperty(unsafe { crate::javax::xml::transform::OutputKeys::OutputKeys_INDENT.clone() }.clone(), ({ let java_field = jcall!(booleanFactory).YES.clone(); java_field }).clone());
        return transformer.clone();
    }
    

    // throws TransformerConfigurationException
    // Java overloaded method: Rust needs a different name
    pub fn createTransformer(&mut self) -> Option<Rc<RefCell<Transformer>>> {
        let mut currentIndent: i32 = 0;
        let mut currentIgnoreDeclaration: bool = false;
        { // synchronized (self)
            currentIndent = self.indent.clone();
            currentIgnoreDeclaration = self.ignoreDeclaration.clone();
        }
        return self.createTransformer2(currentIndent.clone(), currentIgnoreDeclaration.clone());
    }
    

    // throws Exception
    pub fn format(&mut self, mut xmlString: String) -> String {
        return { let java_arguments = (xmlString.clone(), self.createTransformer(),); self.formatWithTransformer(java_arguments.0, java_arguments.1) };
    }
    

    // throws Exception
    pub fn formatWithTransformer(&mut self, mut xmlString: String, mut transformer: Option<Rc<RefCell<Transformer>>>) -> String {
        let mut src: Option<Rc<RefCell<InputSource>>> = InputSource::new1_Reader(StringReader::new(xmlString.clone()).map(|reference| reference as Rc<RefCell<dyn crate::java::io::Reader::ReaderDyn>>));
        let mut document: Option<Rc<RefCell<Document>>> = jcall!(jcall!(DocumentBuilderFactory::newInstance()).newDocumentBuilder()).parse(src.clone());
        let mut out: Option<Rc<RefCell<dyn crate::java::io::Writer::WriterDyn>>> = StringWriter::new().map(|reference| reference as Rc<RefCell<dyn crate::java::io::Writer::WriterDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::java::io::Writer::WriterDyn>>);
        jcall!(transformer).transform(DOMSource::new(document.clone()), StreamResult::new(out.clone()));
        return jcall!(out).as_Writer_mut().toString();
    }
    

    // throws Exception
    pub fn toString(mut document: Option<Rc<RefCell<Document>>>) -> String {
        let java_try_result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut domSource: Option<Rc<RefCell<DOMSource>>> = DOMSource::new(document.clone());
            let mut byteArrayOutputStream: Option<Rc<RefCell<crate::java::io::OutputStream::OutputStream>>> = crate::java::io::OutputStream::OutputStream::new();
            let mut streamResult: Option<Rc<RefCell<StreamResult>>> = StreamResult::new(byteArrayOutputStream.clone());
            let mut copyTransformerFactory: Option<Rc<RefCell<TransformerFactory>>> = TransformerFactory::newInstance();
            let mut copyTransformer: Option<Rc<RefCell<Transformer>>> = jcall!(copyTransformerFactory).newTransformer();
            jcall!(copyTransformer).transform(domSource.clone(), streamResult.clone());
            return Some(jcall!(byteArrayOutputStream).toString());
        })) {
            Ok(java_return) => java_return,
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            panic!("{:?}", e);
            None
            }
        };if let Some(java_return) = java_try_result { return java_return; }unreachable!("try statement")
    }
}

