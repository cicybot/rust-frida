(()=>{
    if(window._debug){
        console.log("[SY]code init!! v2")
    }

    window.autoShowAnswer = localStorage.getItem("autoShowAnswer") === "1";
    window.currentQid = localStorage.getItem("currentQid") || undefined;
    window.answers = {};

    
    window._on_movemove = (e) => { 
        
    };  

    window._on_moveenter = (e) => { 
        
    };  

    window._on_moveout = () => {
        
    };  

    let style_01 = document.getElementById("style_01")
    if(style_01){
        style_01.remove()
    }
    if(!style_01){
        style_01 = document.createElement('style')
        style_01.id = "style_01"
        document.body.appendChild(style_01)
    }
    style_01.innerHTML = '.__sel_node{cursor:help!important}'
    //console.log(style_01.outerHTML)

    let debug_pannel = document.getElementById("debug_pannel")

    if(!debug_pannel && window._debug){ 
        debug_pannel = document.createElement("pre");
        debug_pannel.id = "debug_pannel";
        debug_pannel.style.position = "fixed"
        debug_pannel.style.zIndex = "100000"
        debug_pannel.style.left = "24px"
        debug_pannel.style.top = "48px"
        debug_pannel.style.display = "none"
        debug_pannel.style.backgroundColor = "red"
        debug_pannel.style.color = "white"
        debug_pannel.style.borderRadius = "12px"
        debug_pannel.style.padding = "12px"
        
        debug_pannel.style.opacity = "0.8"
        debug_pannel.style.overflow = "auto"
        debug_pannel.style.width = "360px"
        debug_pannel.style.height = "360px"
        document.body.append(debug_pannel)
    }

    function getIndexFromChar(c){
        return c.charAt(0).toUpperCase().charCodeAt(0) - 'A'.charCodeAt(0);
    }
    function log_debug(...args){
        if(window._debug){
            console.log("[DEG]",...args)
        }
    }
    
    
    window.hasSelectClass = ()=>{
        const items = document.querySelectorAll(".__sel_node")
        return items.length > 0;
    }
    window.isMc = ()=>{
        const items = document.querySelectorAll(".mc-answer-container")
        return items.length > 0;
    }
    
    window.hasQuestionInputItem = (id)=>{
        if(!id){
            return false;
        }
        const item = document.querySelector(".question-stem-"+id)
        return item ? item : false;
    }
    window.handlePointer = ()=>{
        const items = document.querySelectorAll(".mc-answer-container")
        if(items.length === 0){
            log_debug("mc options is null")
            return;
        }

        if(!autoShowAnswer){
            log_debug("autoShowAnswer is false")
            return;
        }
        if(!currentQid){
            log_debug("currentQid is null")
            return;
        }
        if(!answers[currentQid]){
            log_debug("no answers")
            return;
        }
        
        if(answers[currentQid].length !== 1){
            log_debug("no answers")
            return;
        }
        const a = answers[currentQid]
        const index = getIndexFromChar(a)
        if (items[index].className.indexOf("__sel_node") === -1) {
            items[index].className = items[index].className + " __sel_node";
            log_debug("add __sel_node",index)
        }
    }
    window.removePointer = ()=>{
        const __select = document.querySelector(".__sel_node");
        if(__select){
            log_debug("[removePointer]",__select.className)
            __select.className = __select.className.replace(" __sel_node","")
            log_debug("[removePointer]",__select.className)
        }else{
            log_debug("[removePointer] no select node")
        }
    }

    window.createAnswerDiv = ()=>{
        if(!document.querySelector("#answer")){
            const answerSpan = document.createElement("div");
            answerSpan.id = "answer";
            answerSpan.style.position = "fixed"
            answerSpan.style.zIndex = "100000"
            answerSpan.style.right = "18px"
            answerSpan.style.color = "#bdbcbc"
            answerSpan.style.fontSize = "12px"
            answerSpan.style.bottom = "64px"
            document.body.append(answerSpan)
        }
    }
    window.handleJsonParse = (text,o)=>{
        if(o && o.id && o.spid && o.program && o.subject){
            window.answers = {}
            console.log("[SY]01"+text)
        }
    }
    if(!window.orgJsonParse){
        window.orgJsonParse = JSON.parse;
        JSON.parse = function(text) {
            const o = window.orgJsonParse.apply(this, arguments);
            handleJsonParse(text,o)
            return o;
        };
    }

    window.onChangeCid = (questionId)=>{
        window.currentQid = questionId
        localStorage.setItem("currentQid",questionId)
        console.log("[SY]10"+questionId)
    }
    window.handleJsonStringify = (o)=>{
        if(o && o.questionId && o.counter !== undefined){
            if(window.currentQid !== o.questionId){
                window.onChangeCid(o.questionId)
            }
        }else if(o && o.questionId && o.questionNumber !== undefined && o.sectionName !== undefined){
            if(window.currentQid !== o.questionId){
                window.onChangeCid(o.questionId)
            }
        }else if(o && o.targetQuestionId && !o.targetQuestionNumber.startsWith("answer")&& !o.targetQuestionNumber.startsWith("section")){
            if(window.currentQid !== o.targetQuestionId){
                window.onChangeCid(o.targetQuestionId)
            }
        }
    }
    if(!window.orgJsonStringify){
        window.orgJsonStringify = JSON.stringify;
        JSON.stringify = function(o) {
            const r = window.orgJsonStringify.apply(this, arguments);
            window.handleJsonStringify(o)
            return r;
        };
    }

    window.hasQestionNumber = ()=>{
        const sn = document.querySelector(".question-number-display>div")
        return !!sn;
    }

    window.handleKey = ()=>{
        window.autoShowAnswer = !window.autoShowAnswer
        localStorage.setItem("autoShowAnswer",window.autoShowAnswer ? "1":"0");
        if(window.currentQid && (!window.answers[window.currentQid] || window.autoShowAnswer)){
            console.log("[SY]11"+window.currentQid)
        }
    }
    if(!window.keydownBinded){
        window.keydownBinded = true;
        document.addEventListener('keydown', (event) => {
            if (event.ctrlKey) {
                window.handleKey()
            }
        });
    }

    if(!window.loopGetAnswer){
        window.loopGetAnswer = true;
        setInterval(()=>{
            if(!window.hasQestionNumber()){
                window.currentQid = undefined;
            }else{
                console.log("[SY]02")
            }
        },500)
    }
    window.loopGap = 800 
    window.loopGetAnswer1 = false;

    window.loopFunction = ()=>{
        const isMcOption = window.isMc();

        const questionInput = window.hasQuestionInputItem(currentQid)

        const hasQestionNumber = window.hasQestionNumber()
        const hasSelectClassName = window.hasSelectClass();
        const currentAs = answers[currentQid] !==undefined ?  answers[currentQid] : ""
        const currentMcIndex = Boolean(currentAs.length === 1 && isMcOption) ? getIndexFromChar(currentAs) : -1
       
        if(debug_pannel){
             debug_pannel.innerHTML = JSON.stringify({
                hasSelectClassName,
                currentMcIndex,
                currentAs,
                currentQid,
                autoShowAnswer,
                isMcOption,
                questionInput:!!questionInput,
                answers
            },null,2)
            if(!hasQestionNumber){
                debug_pannel.style.display = "none";
            }else{
                debug_pannel.style.display = !window._debug ? "none":"block";
            }
        }
            
        if(!autoShowAnswer){
            window.removeAnswer();
            return;
        }
        if(!isMcOption && questionInput){
            if(currentAs.length > 0){
                let item = document.querySelector("#__input_item_res")
                if(!item){
                    item = document.createElement("span")
                    item.id="__input_item_res"
                    item.style.display = 'inline'
                    item.style.paddingLeft = '8px'
                    const {lastElementChild} = questionInput
                    if(lastElementChild){
                        lastElementChild.appendChild(item)
                    }else{
                        questionInput.appendChild(item)
                    }
                }
                item.innerHTML = currentAs
            }
            
        }
         if(isMcOption && currentMcIndex > -1){
            if(!hasSelectClassName){
                window.handlePointer();
            }
        }
    }
    window.removeAnswer = ()=>{
        const hasSelectClassName = window.hasSelectClass();
        if(hasSelectClassName){
            window._on_moveout();
            window.removePointer()
        }
        let item = document.querySelector("#__input_item_res")
        if(item){
            item.remove();
        }
    }

    if(!window.loopGetAnswer1){
        window.loopGetAnswer1 = true;
        setInterval(()=>{
            window.loopFunction()
        },window.loopGap)
    }
    
    window.setAnswers = (answers)=>{
        window.answers = answers;
    }
})()


